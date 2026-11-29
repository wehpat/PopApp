#[cfg(debug_assertions)]
pub struct DevTimer {
    label: &'static str,
    started_at: std::time::Instant,
}

#[cfg(debug_assertions)]
impl DevTimer {
    pub fn start(label: &'static str) -> Self {
        use std::io::Write;
        println!("[POP:START] {}", label);
        let _ = std::io::stdout().flush();
        Self {
            label,
            started_at: std::time::Instant::now(),
        }
    }

    pub fn label(&self) -> &'static str {
        self.label
    }

    pub fn elapsed_ms(&self) -> f64 {
        self.started_at.elapsed().as_secs_f64() * 1000.0
    }
}

#[cfg(not(debug_assertions))]
pub struct DevTimer;

#[cfg(not(debug_assertions))]
impl DevTimer {
    #[inline(always)]
    pub fn start(_label: &'static str) -> Self {
        Self
    }
}

#[macro_export]
macro_rules! dev_start {
    ($label:expr) => {
        $crate::helpers::loggers::DevTimer::start($label)
    };
}

#[macro_export]
macro_rules! dev_end {
    ($timer:expr) => {
        #[cfg(debug_assertions)]
        {
            use std::io::Write;
            println!(
                "[POP:END]   {} ({:.2}ms)",
                $timer.label(),
                $timer.elapsed_ms()
            );
            let _ = std::io::stdout().flush();
        }
        #[cfg(not(debug_assertions))]
        {
            let _ = &$timer;
        }
    };
    ($timer:expr, $($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            use std::io::Write;
            println!(
                "[POP:END]   {} ({:.2}ms) -- Data: {}",
                $timer.label(),
                $timer.elapsed_ms(),
                format_args!($($arg)*)
            );
            let _ = std::io::stdout().flush();
        }
        #[cfg(not(debug_assertions))]
        {
            let _ = &$timer;
        }
    };
}

#[macro_export]
macro_rules! dev_log {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            use std::io::Write;
            println!("[POP:INFO]  {}", format_args!($($arg)*));
            let _ = std::io::stdout().flush();
        }
    };
}

#[macro_export]
macro_rules! dev_err {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            eprintln!("[POP:ERR]   {}", format_args!($($arg)*));
        }
    };
}