from dataclasses import dataclass

@dataclass
class SerialMessage:
    type: str
    arg1: int
    arg2: int
    arg3: int
    arg4: int


def parse_serial_line(line: str) -> SerialMessage:
    parts = line.strip().split()
    if len(parts) != 5:
        raise ValueError(f"Invalid serial line: {line}")
    type = parts[0]
    args = [int(p) for p in parts[1:]]  # convert '+0000' → int
    return SerialMessage(type=type, arg1=args[0], arg2=args[1], arg3=args[2], arg4=args[3])


def handle_message(msg: SerialMessage):
    if msg.type == "VEL":
        print('need to do something here in the GUI')

