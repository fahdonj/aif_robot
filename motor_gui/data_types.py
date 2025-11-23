from enum import Enum

START_MARKER = 0xAA

class MotorError(Enum):
    NoError = 0
    NoModeSelected = 1
    VelocityOutOfBounds = 2

class MotorMode(Enum):
    NoMode = 0
    VelocityControl = 1
    PositionControl = 2
    TorqueControl = 3

class MotorState(Enum):
    Idle = 0
    Running = 1
    Fault = 2

class CommandMotor:
    def __init__(self):
        self.power_on = False
        self.enable_operation = False
        self.reset_fault = False
        self.stop = False
        self.new_mode = 0
        self.target_velocity = 0  # signed int16

    def to_bytes(self) -> bytes:
        control_bits = (
            (self.power_on << 0)
            | (self.enable_operation << 1)
            | (self.reset_fault << 2)
            | (self.stop << 3)
        )
        vel_bytes = self.target_velocity.to_bytes(2, byteorder="little", signed=True)
        return bytes([control_bits, self.new_mode]) + vel_bytes
    

class CommandFrame:
    def __init__(self):
        self.seq_id = 1
        self.motors = [CommandMotor() for _ in range(2)]

    def to_bytes(self) -> bytes:
        # Payload: seq_id (u16, little endian) + 4 motors
        payload = bytearray(self.seq_id.to_bytes(2, "big"))
        for m in self.motors:
            payload += m.to_bytes()

        # Compute XOR checksum
        checksum = 0
        for b in payload:
            checksum ^= b

        # Frame: [START_MARKER][payload][checksum]
        frame = bytearray([START_MARKER]) + payload + bytes([checksum])

        # Increment frame counter
        self.seq_id = (self.seq_id + 1) & 0xFFFF
        return bytes(frame)