"""bt3_procesos.py en cualquier sistema: python probar_procesos.py"""
import os, sys, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "python"))
import bt3_procesos
bt3_procesos.instalar()
from concurrent.futures import ProcessPoolExecutor, as_completed  # noqa: E402
from multiprocessing import Pool  # noqa: E402
import multiprocessing  # noqa: E402

valor = 0


def poner(x):
    global valor
    valor = x


def suma(a, b=0):
    print("esto no puede estropear las respuestas")
    os.system("echo esto tampoco")
    return a + b + valor, os.getpid()


def falla():
    raise ValueError("a propósito")


def muere(marca):
    """La primera vez se cierra a medias, como cuando Android lo cierra."""
    if not os.path.exists(marca):
        open(marca, "w").close()
        os._exit(9)
    return "repetido"


def muere_siempre():
    os._exit(9)


if __name__ == "__main__":
    import tempfile
    with ProcessPoolExecutor(3, mp_context=multiprocessing.get_context("spawn"), initializer=poner, initargs=(100,)) as e:
        f = {e.submit(suma, k, b=1): k for k in range(40)}
        assert all(x.result()[0] == f[x] + 101 for x in as_completed(f))
        assert 1 < len({x.result()[1] for x in f}) <= 3
        try:
            e.submit(falla).result()
            raise SystemExit("no ha llegado el error")
        except ValueError as x:
            assert str(x) == "a propósito"
        assert e.submit(muere, os.path.join(tempfile.mkdtemp(), "x")).result() == "repetido"
        try:
            e.submit(muere_siempre).result()
            raise SystemExit("no ha llegado el error")
        except bt3_procesos.Roto:
            pass
        assert len(e.submit(bytes, 50_000_000).result()) == 50_000_000
        assert e.submit(suma, 1).result()[0] == 101
    with Pool(8, poner, (5,)) as p:
        assert sorted(x[0] for x in p.imap_unordered(suma, range(20), 1)) == list(range(5, 25))
        assert [x[0] for x in p.map(suma, range(9), 1)] == list(range(5, 14))
        assert [x[0] for x in p.starmap(suma, [(1, 2), (3, 4)], chunksize=1)] == [8, 12]
    print("bien")
