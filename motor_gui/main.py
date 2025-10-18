import logging
import sys
import threading
from PyQt6.QtCore import QThread

import constants
from setup_logger import setup_logger
from gui import QApplication, MainWindow 
from serial_handler import SerialHandler


# Configure Logger
#logger = setup_logger()

app = QApplication(sys.argv)
window = MainWindow()
window.show()

serial_handler = SerialHandler(constants.PORT, constants.BAUDRATE, constants.TIMEOUT)

thread = QThread()
serial_handler.moveToThread(thread)

thread.started.connect(serial_handler.run)

serial_handler.new_message.connect(window.update_rpm)

window.send_command = serial_handler.send_command

app.aboutToQuit.connect(lambda: setattr(serial_handler, "running", False))
app.aboutToQuit.connect(thread.quit)
app.aboutToQuit.connect(thread.wait)

thread.start()

app.exec()