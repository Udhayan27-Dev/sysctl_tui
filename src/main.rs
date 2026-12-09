use std::collections::VecDeque;
use std::sync::mpsc::TryRecvError;
use std::time::{self, Duration, Instant};
use ratatui::{DefaultTerminal, Frame};
use ratatui::crossterm::event::{self,Event,KeyEvent,KeyCode,KeyEventKind};
use ratatui::widgets::Paragraph;

const TICK_RATE: Duration = Duration::from_millis(500);

struct App{
    running:bool,
    ticks:u64,
    key_presses: u64,
}

impl App{
    fn new() -> Self{
        Self{
            running:true,
            ticks:0,
            key_presses:0,
        }
    }

    fn run(&mut self, terminal:&mut  DefaultTerminal) -> std::io::Result<()>{
        let mut last_tick = Instant::now();

        while self.running{
            terminal.draw(|frame| self.render(frame))?;

            let timeout = TICK_RATE.saturating_sub(last_tick.elapsed());

           if event::poll(timeout)? {
               if let Event::Key(key) = event::read()? {
                   self.handle_key(key);
               }
           }

           if last_tick.elapsed() >= TICK_RATE {
               self.on_tick();
               last_tick = Instant::now();
           }
        }
     Ok(())

    }

    fn handle_key(&mut self,key:KeyEvent){
        if key.kind != KeyEventKind::Press{
            return;
        }
        self.key_presses += 1;

        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            _ => {}
        }
    }

    fn on_tick(&mut self) {
        self.ticks += 1;
    }

    fn render(&mut self,frame: &mut Frame){
        let text = format!("Rattatui is live ,ticks: #{},key presses: #{}",self.ticks,self.key_presses);
        frame.render_widget(Paragraph::new(text), frame.area());
    }
}

fn main() -> std::io::Result<()>{
    ratatui::run(|terminal| App::new().run(terminal))
}