import sys
from PyQt6.QtWidgets import QApplication, QMainWindow, QWidget, QVBoxLayout, QHBoxLayout, QRadioButton, QSlider, QLabel
from PyQt6.QtCore import Qt
from matplotlib.backends.backend_qtagg import FigureCanvasQTAgg as FigureCanvas
from matplotlib.figure import Figure

class MainWindow(QMainWindow):
    def __init__(self):
        super().__init__()
        self.setWindowTitle("Motor Control")
        self.resize(1000, 500)

        container = QWidget()
        layout = QVBoxLayout()

        row = QHBoxLayout()
        
        radio = QRadioButton("Motor")
        radio.toggled.connect(lambda checked: print(f"Motor {'Enabled' if checked else 'Disabled'}"))
        row.addWidget(radio)
        
        slider = QSlider(Qt.Orientation.Horizontal)
        slider.setRange(0, 100)
        
        label = QLabel("0%")
        slider.valueChanged.connect(lambda v, l=label: (l.setText(f"{v}%"), print(f"Motor Velocity: {v}%")))
        
        row.addWidget(slider)
        row.addWidget(label)

        layout.addLayout(row)

        # Chart
        self.figure = Figure(figsize=(6, 4))
        self.canvas = FigureCanvas(self.figure)
        self.ax = self.figure.add_subplot(111)
        self.ax.set_title("Velocity Over Time")
        self.ax.set_xlabel("Time (s)")
        self.ax.set_ylabel("Velocity (%)")
        layout.addWidget(self.canvas)        

        container.setLayout(layout)
        self.setCentralWidget(container)

app = QApplication(sys.argv)
window = MainWindow()
window.show()
app.exec()