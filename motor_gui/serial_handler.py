#!/usr/bin/env python3
import serial
import threading
import time
from data_types import MotorError, MotorMode, MotorState, CommandFrame
from shared_data import command_frame, command_lock   

START_MARKER = 0xAA
FRAME_ID_SIZE = 2
FEEDBACK_SIZE = 10   # 4 motors × 5 bytes each
CHECKSUM_SIZE = 1
FRAME_SIZE = 1 + FRAME_ID_SIZE + FEEDBACK_SIZE + CHECKSUM_SIZE
PORT = '/dev/ttyACM0'
BAUD = 115200
class SerialHandler:
    def __init__(self, port, baudrate=9600, timeout=0.01):
        self.port = port
        self.baudrate = baudrate
        self.timeout = timeout
        self.running = True
        self.serial = None

        try:
            self.serial = serial.Serial(self.port, self.baudrate, timeout=self.timeout)
            time.sleep(2)  # allow Arduino to reset
            print(f"[SerialHandler] Connected to {self.port} at {self.baudrate} baud.")
        except serial.SerialException as e:
            print(f"[SerialHandler] Failed to open serial port: {e}")
            self.running = False
            return

        # Start background reading thread
        self.rx_thread = threading.Thread(target=self.read_loop, daemon=True)
        self.tx_thread = threading.Thread(target=self.write_loop, daemon=True)
        self.rx_thread.start()
        self.tx_thread.start()

    def stop_process(self):
        self.running = False
        if self.serial and self.serial.is_open:
            self.serial.close()
        print("[SerialHandler] Stopped.")

    def read_loop(self):
        buffer = bytearray()

        while self.running and self.serial and self.serial.is_open:
            byte = self.serial.read(1)
            if not byte:
                continue

            buffer += byte

            # Look for start marker
            if len(buffer) >= 1 and buffer[0] != START_MARKER:
                buffer.pop(0)
                continue

            # Process a complete frame
            if len(buffer) >= FRAME_SIZE:
                frame = bytes(buffer[:FRAME_SIZE])
                print("\n[SerialHandler] Received frame: ", " ".join(f"{b:02X}" for b in frame))

                buffer = buffer[FRAME_SIZE:]
                if self.verify_checksum(frame):
                    parsed = self.parse_feedback(frame)
                    self.display_feedback(parsed)
                else:
                    print("[SerialHandler] Invalid checksum.")

    def write_loop(self):
        while self.running and self.serial and self.serial.is_open:
            with command_lock:  # 🔒 lock during access
                if command_frame:
                    frame = command_frame.to_bytes()
            print("\n[SerialHandler] Sending frame: ", " ".join(f"{b:02X}" for b in frame))
            self.serial.write(frame)
            time.sleep(1)  # 50 ms

    def verify_checksum(self, frame: bytes) -> bool:
        if len(frame) != FRAME_SIZE:
            return False
        data = frame[1:-1]  # exclude start marker and checksum
        checksum = 0        # using xor checksum8
        for b in data:
            checksum ^= b
        return checksum == frame[-1]

    def parse_feedback(self, frame: bytes):
        frame_id = int.from_bytes(frame[1:3], "big")
        data = frame[3:-1]
        motors = []

        for i in range(0, len(data), 5):
            chunk = data[i:i+5]
            if len(chunk) < 5:
                continue
            state, mode, vel_hi, vel_lo, err = chunk
            velocity = (vel_lo << 8) | vel_hi
            if velocity & 0x8000:  # convert to signed 16-bit
                velocity -= 0x10000
            motors.append({
                "state": state,
                "mode": mode,
                "velocity": velocity,
                "error": err,
            })

        return {"frame_id": frame_id, "motors": motors}

    def display_feedback(self, feedback):
        print(f"[SerialHandler] Frame ID {feedback['frame_id']:04X}")
        for idx, m in enumerate(feedback['motors'], start=1):
            try:
                state_name = MotorState(m['state']).name
            except ValueError:
                state_name = f"Unknown({m['state']:02X})"

            try:
                mode_name = MotorMode(m['mode']).name
            except ValueError:
                mode_name = f"Unknown({m['mode']:02X})"

            try:
                error_name = MotorError(m['error']).name
            except ValueError:
                error_name = f"Unknown({m['error']:02X})"

            print(
                f"  M{idx}: "
                f"State={state_name:<8} "
                f"Mode={mode_name:<15} "
                f"Velocity={m['velocity']:>6d} "
                f"Err={error_name}"
            )

# if __name__ == "__main__":
#     handler = SerialHandler(PORT, BAUD)

#     try:
#         while True:
#             time.sleep(0.1)
#     except KeyboardInterrupt:
#         handler.stop_process()