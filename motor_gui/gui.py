from PyQt6.QtWidgets import QApplication, QMainWindow, QWidget, QVBoxLayout, QHBoxLayout, QRadioButton, QSlider, QLabel
from PyQt6.QtCore import Qt
from messages import SerialMessage


class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Motor Control")
        self.resize(1000, 500)

        container = QWidget()
        layout = QVBoxLayout()

        row = QHBoxLayout()
        
        self.radio = QRadioButton("Motor")
        self.radio.toggled.connect(self.on_motor_toggle)
        row.addWidget(self.radio)
        
        self.slider = QSlider(Qt.Orientation.Horizontal)
        self.slider.setRange(0, 100)
        self.slider.valueChanged.connect(self.on_slider_change)
        row.addWidget(self.slider)
        
        self.label = QLabel("0%")
        row.addWidget(self.label)

        layout.addLayout(row)

        self.rpm_label = QLabel("RPM: ---")
        self.rpm_label.setStyleSheet("font-size: 36px; font-weight: bold;")
        layout.addWidget(self.rpm_label) 

        container.setLayout(layout)
        self.setCentralWidget(container)

        self.send_command = None


    def update_rpm(self, msg: SerialMessage):
        if msg.type == "VEL" and msg.arg1 != 1:
            self.rpm_label.setText(f"RPM: {msg.arg1}")


    def on_motor_toggle(self, checked):
        print(f"Motor {'Enabled' if checked else 'Disabled'}")
        if self.send_command:
            cmd = f"ENA {1 if checked else 0} 0 0 0"
            self.send_command(cmd)


    def on_slider_change(self, value):
        self.label.setText(f"{value}%")
        print(f"Motor Velocity: {value}%")
        if self.send_command:
            cmd = f"VEL {int(value * 170 / 100)} 0 0 0"
            self.send_command(cmd)
