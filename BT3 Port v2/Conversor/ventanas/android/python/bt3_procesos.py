"""ProcessPoolExecutor y multiprocessing.Pool sin semáforos: cada trabajador es otro Python, y se habla con él por su entrada y su salida.

Solo lo que usa el conversor. Como con «spawn», el trabajador vuelve a leer el guion principal con el nombre __mp_main__. Si Android cierra un trabajador por
falta de memoria, su encargo se repite una vez en otro; los exportadores lo admiten, porque cada uno escribe siempre lo mismo.
BT3_HILOS es el máximo de trabajadores de cada grupo."""
import concurrent.futures as cf, os, pickle, queue, struct, subprocess, sys, threading, traceback


class Roto(cf.BrokenExecutor):
    """El trabajador se ha cerrado dos veces con el mismo encargo."""


def _leer(f):
    n = f.read(8)
    if len(n) < 8:
        raise EOFError
    b = f.read(struct.unpack("<Q", n)[0])
    return b


def _escribir(f, b):
    f.write(struct.pack("<Q", len(b)))
    f.write(b)
    f.flush()


_uno = threading.Lock()       # en Windows, dos a la vez heredarían cada uno la entrada del otro, que no se cerraría nunca


class _Trabajador:
    def __init__(self, inicio):
        with _uno:
            self.p = subprocess.Popen([sys.executable, "-B", os.path.abspath(__file__)], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        _escribir(self.p.stdin, inicio)

    def pide(self, b):
        _escribir(self.p.stdin, b)
        return _leer(self.p.stdout)

    def cerrar(self, ya=False):
        if ya:
            self.p.kill()
        try:
            self.p.stdin.close()
        except OSError:
            pass
        self.p.wait()
        self.p.stdout.close()


def _cuantos(n):
    n = n or os.cpu_count() or 1
    tope = os.environ.get("BT3_HILOS", "")
    return max(1, min(n, int(tope)) if tope.isdigit() else n)


class Ejecutor(cf.Executor):
    """concurrent.futures.ProcessPoolExecutor."""
    def __init__(self, max_workers=None, mp_context=None, initializer=None, initargs=(), **_):
        from multiprocessing import spawn
        datos = spawn.get_preparation_data("bt3")
        datos.pop("authkey", None)          # solo se deja pasar a los procesos de multiprocessing
        # en dos partes: la función de inicio puede ser del guion principal, que el trabajador aún no ha leído
        self._inicio = pickle.dumps((datos, pickle.dumps((initializer, initargs))))
        self._n, self._cola, self._hilos, self._cerrado, self._vivos = _cuantos(max_workers), queue.SimpleQueue(), [], False, set()
        self._cerrojo = threading.Lock()

    def submit(self, fn, /, *args, **kw):
        with self._cerrojo:
            if self._cerrado:
                raise RuntimeError("cannot schedule new futures after shutdown")
            f = cf.Future()
            self._cola.put((f, fn, args, kw))
            if len(self._hilos) < self._n:
                h = threading.Thread(target=self._atender, daemon=True)
                self._hilos.append(h)
                h.start()
        return f

    def _atender(self):
        t = None
        try:
            while True:
                x = self._cola.get()
                if x is None:
                    return
                f, fn, args, kw = x
                if f.set_running_or_notify_cancel():
                    try:
                        b = pickle.dumps((fn, args, kw), pickle.HIGHEST_PROTOCOL)
                        for vez in range(2):
                            try:
                                if t is None:
                                    t = _Trabajador(self._inicio)
                                    self._vivos.add(t)
                                r = t.pide(b)
                                break
                            except (OSError, EOFError):
                                codigo = None
                                if t is not None:
                                    self._vivos.discard(t)
                                    t.cerrar(True)
                                    codigo = t.p.returncode
                                    t = None
                                if vez or self._cerrado:
                                    raise Roto("the worker closed (%s)" % codigo) from None
                                print("aviso: se ha cerrado un trabajador (%s); se repite" % codigo, file=sys.stderr, flush=True)
                        bien, valor = pickle.loads(r)
                    except BaseException as e:
                        f.set_exception(e)
                    else:
                        if bien:
                            f.set_result(valor)
                        else:
                            f.set_exception(valor)
                    del f, x
        finally:
            if t is not None:
                self._vivos.discard(t)
                t.cerrar()

    def shutdown(self, wait=True, *, cancel_futures=False):
        with self._cerrojo:
            if not self._cerrado:
                self._cerrado = True
                if cancel_futures:
                    while not self._cola.empty():
                        x = self._cola.get()
                        if x:
                            x[0].cancel()
                for _ in self._hilos:
                    self._cola.put(None)
        if wait:
            for h in self._hilos:
                h.join()


class Piscina:
    """multiprocessing.Pool."""
    def __init__(self, processes=None, initializer=None, initargs=(), maxtasksperchild=None, context=None):
        self._e = Ejecutor(processes, initializer=initializer, initargs=initargs)

    def starmap(self, fn, lista, chunksize=None):
        return [f.result() for f in [self._e.submit(fn, *x) for x in lista]]

    def map(self, fn, lista, chunksize=None):
        return self.starmap(fn, [(x,) for x in lista])

    def imap(self, fn, lista, chunksize=1):
        for f in [self._e.submit(fn, x) for x in lista]:
            yield f.result()

    def imap_unordered(self, fn, lista, chunksize=1):
        for f in cf.as_completed([self._e.submit(fn, x) for x in lista]):
            yield f.result()

    def apply(self, fn, args=(), kwds={}):
        return self._e.submit(fn, *args, **kwds).result()

    def close(self):
        self._e.shutdown(False)

    def join(self):
        self._e.shutdown()

    def terminate(self):
        self._e.shutdown(False, cancel_futures=True)
        for t in list(self._e._vivos):
            t.p.kill()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.terminate()


def instalar():
    import multiprocessing
    cf.ProcessPoolExecutor, multiprocessing.Pool = Ejecutor, Piscina


def _trabajar():
    entra, sale = os.fdopen(os.dup(0), "rb"), os.fdopen(os.dup(1), "wb")
    # lo que escriba un exportador no puede mezclarse con las respuestas
    nulo = os.open(os.devnull, os.O_RDONLY)
    os.dup2(nulo, 0)
    os.dup2(2, 1)
    datos, inicio = pickle.loads(_leer(entra))
    from multiprocessing import spawn
    sys.modules["bt3_procesos"] = sys.modules["__main__"]
    instalar()
    spawn.prepare(datos)
    fn, args = pickle.loads(inicio)
    if fn:
        fn(*args)
    while True:
        try:
            b = _leer(entra)
        except EOFError:
            return
        try:
            fn, args, kw = pickle.loads(b)
            r = pickle.dumps((True, fn(*args, **kw)), pickle.HIGHEST_PROTOCOL)
        except BaseException as e:
            try:
                r = pickle.dumps((False, e))
                pickle.loads(r)
            except Exception:
                r = pickle.dumps((False, RuntimeError(traceback.format_exc()[-2000:])))
        _escribir(sale, r)


if __name__ == "__main__":
    _trabajar()
    sys.stdout.flush()
    os._exit(0)
