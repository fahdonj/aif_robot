import sys
from PyQt6.QtWidgets import (
    QApplication, QMainWindow, QWidget,
    QVBoxLayout, QHBoxLayout, QLabel,
    QSlider, QPushButton, QComboBox, QGroupBox
)
from PyQt6.QtCore import Qt
from shared_data import command_frame, command_lock
from serial_handler import SerialHandler
import threading


class MotorPanel(QGroupBox):
    def __init__(self, motor_index: int):
        super().__init__(f"Motor {motor_index + 1}")
        self.motor_index = motor_index

        layout = QVBoxLayout()

        # Power
        self.power_button = QPushButton("Power OFF")
        self.power_button.setCheckable(True)
        self.power_button.clicked.connect(self.on_power_toggle)
        layout.addWidget(self.power_button)
        
        # --- Reset Fault ---
        self.reset_button = QPushButton("Reset Fault")
        self.reset_button.setCheckable(True)
        self.reset_button.clicked.connect(self.on_reset_toggle)
        layout.addWidget(self.reset_button)

        # Mode
        self.mode_combo = QComboBox()
        self.mode_combo.addItems(["NoMode (0)", "Velocity (1)", "Position (2)", "Torque (3)"])
        self.mode_combo.currentIndexChanged.connect(self.on_mode_change)
        layout.addWidget(self.mode_combo)

        # Velocity
        row = QHBoxLayout()
        self.slider = QSlider(Qt.Orientation.Horizontal)
        self.slider.setRange(-110, 110)
        self.slider.setValue(0)
        self.slider.valueChanged.connect(self.on_velocity_change)
        row.addWidget(QLabel("Vel:"))
        row.addWidget(self.slider)
        self.vel_label = QLabel("0")
        row.addWidget(self.vel_label)
        layout.addLayout(row)

        self.setLayout(layout)

    def on_power_toggle(self):
        with command_lock:
            m = command_frame.motors[self.motor_index]
            m.power_on = self.power_button.isChecked()
        self.power_button.setText("Power ON" if self.power_button.isChecked() else "Power OFF")

    def on_mode_change(self, index):
        with command_lock:
            m = command_frame.motors[self.motor_index]
            m.new_mode = index

    def on_velocity_change(self, value):
        self.vel_label.setText(str(value))
        with command_lock:
            m = command_frame.motors[self.motor_index]
            m.target_velocity = value

    def on_reset_toggle(self):
        with command_lock:
            m = command_frame.motors[self.motor_index]
            m.reset_fault = True

        # Automatic reset after a certain amount of time
        threading.Timer(0.5, self.clear_reset_fault).start()                    

    def clear_reset_fault(self):
        with command_lock:
            command_frame.motors[self.motor_index].reset_fault = False


class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("4-Motor Control")
        self.resize(900, 300)

        container = QWidget()
        layout = QHBoxLayout()

        # 4 panels, one per motor
        for i in range(2):
            layout.addWidget(MotorPanel(i))

        container.setLayout(layout)
        self.setCentralWidget(container)


if __name__ == "__main__":
    app = QApplication(sys.argv)

    handler = SerialHandler("/dev/ttyACM0", 115200)

    win = MainWindow()
    win.show()

    sys.exit(app.exec())