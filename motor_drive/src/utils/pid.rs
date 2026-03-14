pub struct Pid 
{
    /* Controller gains */
    kp : f32,
    ki : f32,
    kd : f32,

    /* Derivative low-pass filter time constant */
    tau : f32,

    /* Output limits */
    output_min : f32,
    output_max : f32,

    /* Sample time (seconds) */
    dt : f32,

    /* Internal state */
    integrator : f32,
    previous_error : f32,
    differentiator : f32,
    previous_measurement: f32,

    /* Controller output*/
    output : f32,
}

impl Pid{
    pub fn new() -> Self {
        Pid{
            kp : 0.0,
            ki : 0.0,
            kd : 0.0,
            tau : 0.0,
            output_min : 0.0,
            output_max : 0.0,
            dt : 0.0,
            integrator : 0.0,
            previous_error : 0.0,
            differentiator : 0.0,
            previous_measurement : 0.0,
            output : 0.0,
        }
    }

    pub fn set_gains(&mut self, kp: f32, ki: f32, kd: f32) {
        self.kp = kp;
        self.ki = ki;
        self.kd = kd;
    }

    pub fn set_tau(&mut self, tau: f32) {
        self.tau = tau;
    }    

    pub fn set_time_sample(&mut self, dt: f32) {
        self.dt = dt;
    }      

    pub fn set_output_limits(&mut self, output_min: f32, output_max: f32) {
        self.output_min = output_min;
        self.output_max = output_max;
    }           

    pub fn reset(&mut self) {
        self.integrator = 0.0;
        self.previous_error = 0.0;
        self.differentiator = 0.0;
        self.previous_measurement = 0.0;
        self.output = 0.0;
    }

    pub fn update(&mut self, setpoint: f32, measurement: f32) -> f32 {
        let error = setpoint - measurement;

        // Proportional
        let proportional = self.kp * error;

        // Integral
        self.integrator += 0.5f32 * self.ki * self.dt * (error + self.previous_error);

        // Clamp integrator
        let integrator_upper_limit = if self.output_max > proportional {
            self.output_max - proportional
        } else {
            0.0f32
        };

        let integrator_lower_limit = if self.output_min < proportional {
            self.output_min - proportional
        } else {
            0.0f32
        };

        self.integrator = self.integrator.clamp(integrator_lower_limit, integrator_upper_limit);



        // Derivative (band-limit differentiator)
        self.differentiator = (2.0 * self.kd * (measurement - self.previous_measurement)
                            + (2.0 * self.tau - self.dt) * self.differentiator)
                            / (2.0 * self.tau + self.dt);

        // Compute output and apply limits
        self.output = proportional + self.integrator + self.differentiator;
        self.output = self.output.clamp(self.output_min, self.output_max);

        // Store error and measurement for next iteration
        self.previous_error = error;
        self.previous_measurement = measurement;        

        self.output
    }
}
