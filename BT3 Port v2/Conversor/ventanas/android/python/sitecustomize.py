"""Lo primero que lee Python en el APK. Android no tiene semáforos con nombre (sem_open), y sin ellos no funcionan ni ProcessPoolExecutor ni multiprocessing.Pool:
aquí se cambian por los de bt3_procesos.py, sin tocar los exportadores. BT3_POOL_PROPIO=1 lo prueba en otro sistema."""
import os, sys

if sys.platform == "android" or hasattr(sys, "getandroidapilevel") or os.environ.get("BT3_POOL_PROPIO"):
    import bt3_procesos
    bt3_procesos.instalar()
