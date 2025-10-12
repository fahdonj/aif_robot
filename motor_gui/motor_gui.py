import sys
from PyQt6.QtWidgets import QApplication, QMainWindow, QWidget, QVBoxLayout, QHBoxLayout, QRadioButton, QSlider, QLabel
from PyQt6.QtCore import Qt

class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("4 Motors Control")
        self.resize(400, 300)

        container = QWidget()
        layout = QVBoxLayout()

        for i in range(1, 5):
            row = QHBoxLayout()
            
            radio = QRadioButton(f"Motor {i}")
            radio.toggled.connect(lambda checked, m=i: print(f"Motor {m} {'Enabled' if checked else 'Disabled'}"))
            row.addWidget(radio)
            
            slider = QSlider(Qt.Orientation.Horizontal)
            slider.setRange(0, 100)
            
            label = QLabel("0%")
            slider.valueChanged.connect(lambda v, m=i, l=label: (l.setText(f"{v}%"), print(f"Motor {m} Velocity: {v}%")))
            
            row.addWidget(slider)
            row.addWidget(label)

            layout.addLayout(row)

        container.setLayout(layout)
        self.setCentralWidget(container)

app = QApplication(sys.argv)
window = MainWindow()
window.show()
app.exec()