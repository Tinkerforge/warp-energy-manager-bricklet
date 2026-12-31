#!/usr/bin/env python3

from pathlib import Path
import sys

EMULATOR_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(EMULATOR_DIR.parent / 'src' / 'bricklib2' / 'emulator'))

from virtual_bricklet import build

build(EMULATOR_DIR, 'XMC1404_Q048x0128', [
    'communication.c',
    'io.c',
    'led.c',
    'bricklib2/emulator/c/warp_rs485.c',
    'bricklib2/emulator/c/wem.c',
    'bricklib2/protocols/tfp/tfp.c',
    'bricklib2/utility/communication_callback.c',
    'bricklib2/utility/crc16.c',
    'bricklib2/utility/pearson_hash.c',
    'bricklib2/utility/ringbuffer.c',
    'bricklib2/warp/meter.c',
    'bricklib2/warp/meter_eastron.c',
    'bricklib2/warp/meter_eltako.c',
    'bricklib2/warp/meter_generic.c',
    'bricklib2/warp/meter_iskra.c',
    'bricklib2/warp/modbus.c',
    'bricklib2/warp/wem/data_storage.c',
    'bricklib2/warp/wem/eeprom.c',
    'bricklib2/warp/wem/littlefs/lfs.c',
    'bricklib2/warp/wem/littlefs/lfs_util.c',
    'bricklib2/warp/wem/sd.c',
    'bricklib2/warp/wem/sd_new_file_objects.c',
], include_dirs=['bricklib2/warp/wem', 'bricklib2/warp/wem/littlefs'], defines=['SIM_COOP_TASK_NESTED'])
