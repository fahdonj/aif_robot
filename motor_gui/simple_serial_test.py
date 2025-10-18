import serial
import time

PORT = "/dev/ttyACM0"   # replace with your Arduino port
BAUDRATE = 115200        # match Arduino baudrate
TIMEOUT = 1              # seconds

# Open serial
ser = serial.Serial(PORT, BAUDRATE, timeout=TIMEOUT)
time.sleep(2)  # wait for Arduino reset
line_bytes = ser.readline()
if line_bytes:
    line = line_bytes.decode(errors='ignore').strip()
    print(f"Received: {line}")

time.sleep(2)  # wait for Arduino reset    

try:
    # 1️⃣ Send a command
    command = "ENA 1 0 0 0\r"
    ser.write(bytes(command, 'utf-8'))
    print(f"Sent: {command.strip()}")

    # 2️⃣ Wait for next line from Arduino

    while True:
        line_bytes = ser.readline()
        if line_bytes:
            line = line_bytes.decode(errors='ignore').strip()
            print(f"Received: {line}")

        time.sleep(0.1)  # wait for Arduino reset               

finally:
    ser.close()