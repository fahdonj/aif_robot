from enum import Enum

class MotorError(Enum):
    NoError = 0
    VelocityOutOfBounds = 1

class MotorMode(Enum):
    NoMode = 0
    VelocityControl = 1
    PositionControl = 2
    TorqueControl = 3

class MotorState(Enum):
    Idle = 0
    Running = 1
    Fault = 2