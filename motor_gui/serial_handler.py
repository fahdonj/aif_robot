import time
import serial
from PyQt6.QtCore import QObject, pyqtSignal, pyqtSlot
from messages import SerialMessage, parse_serial_line

class SerialHandler(QObject):
    new_message = pyqtSignal(SerialMessage)

    def __init__(self, port, baudrate, timeout=0.01):
        super().__init__()
        self.port = port
        self.baudrate = baudrate
        self.timeout = timeout
        self.emit_interval = 0.1
        self.running = True
        try:
            self.ser = serial.Serial(self.port, self.baudrate, timeout=self.timeout)
            time.sleep(2)  # allow Arduino to reset
            print(f"[SerialWorker] Connected to {self.port} at {self.baudrate} baud.")
        except serial.SerialException as e:
            print(f"[SerialWorker] Failed to open serial port: {e}")


    def run(self):
        last_emit_time = 0.0
        latest_msg = None

        while self.running:
            try:
                line = self.ser.readline().decode(errors='ignore').strip()
                if not line:
                    continue

                print(f"[Received by Arduino] {line}")
                msg = parse_serial_line(line)
                latest_msg = msg  # always keep the most recent valid message

                now = time.time()
                if now - last_emit_time >= self.emit_interval:
                    self.new_message.emit(latest_msg)
                    last_emit_time = now

            except ValueError:
                continue
            except serial.SerialException:
                print("[SerialWorker] Serial port error.")
                break

        self.ser.close()
        print("[SerialWorker] Stopped.")


    @pyqtSlot(str)
    def send_command(self, command: str):
        if self.ser and self.ser.is_open:
            try:
                self.ser.write((command + "\r").encode('ascii'))
                print(f"[SerialWorker] Sent: {command}")
            except Exception as e:
                print(f"[SerialWorker] Send error: {e}")