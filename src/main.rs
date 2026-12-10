use std::time::{Duration, Instant};
use ratatui::layout::{Constraint,Layout,Rect};
use ratatui::{DefaultTerminal, Frame};
use ratatui::crossterm::event::{self,Event,KeyEvent,KeyCode};
use ratatui::widgets::{Block, BorderType, Paragraph};
use ratatui::style::{Style,Color,Stylize};
use ratatui::text::{Line,Span};
use sysinfo::{MINIMUM_CPU_UPDATE_INTERVAL,System};

const TICK_RATE: Duration = Duration::from_millis(500);
const MUTED: Color= Color::DarkGray;
const ACCENT: Color = Color::Cyan;

struct App{
    running:bool,
    system:System,
    host_name:String,
    os_name:String
}

impl App{
    fn new() -> Self{

        let mut system = System::new_all().expect("Failed to initialize sysinfo");
        std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_cpu_usage();
        
        Self{
            running:true,
            system,
            host_name:System::host_name().unwrap_or_else(|_| "unknown".to_string()),
            os_name:System::os_version().unwrap_or_else(|_| "unknown OS".to_string()),
            
            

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
               last_tick = Instant::now();
           }
        }
     Ok(())

    }

    fn handle_key(&mut self,key:KeyEvent){
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            _ => {}
        }
    }

    fn on_tick(&mut self){
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
    }

    fn render(&mut self,frame: &mut Frame){
        let [header,top,history, processes,footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(20),
            Constraint::Length(20),
            Constraint::Fill(1),
            Constraint::Length(1),
        ]).areas(frame.area());

        let [cpu,memory] = Layout::horizontal([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ]).areas(top);

        self.render_header(frame, header);
        frame.render_widget(panel("Memory"),memory);
        frame.render_widget(panel("CPU"), cpu);
        frame.render_widget(panel("History"),history);
        frame.render_widget(panel("Process"),processes);
        self.render_footer(frame, footer);
    }

    fn render_header(&mut self,frame: &mut Frame,area: Rect){
        let sep = Span::styled(" |  ", MUTED);
        let line = Line::from(vec![
            "Ratatui Monitor".bold().fg(ACCENT),
            sep,
            Span::raw("Live System Monitor"),
        ]);

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(MUTED);
           

        frame.render_widget(Paragraph::new(line).block(block),area);
    }

    fn render_footer(&mut self,frame:&mut Frame,area:Rect){
        let key = |k: &'static str,desc:&'static str|{
            [
                Span::styled(format!("{k}\t"), Style::new().fg(Color::Black).bg(ACCENT)),
                Span::styled(format!("{desc}\t"),MUTED),
            ]
        };

        let spans:Vec<Span> = [
            key("q","quit")
        ]
        .into_iter()
        .flatten()
        .collect();

        frame.render_widget(Line::from(spans), area)
    }
    
}


fn panel(title:&str) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(MUTED)
        .title(Line::from(format!("{title}")).fg(ACCENT).bold())
}


fn main() -> std::io::Result<()>{
    ratatui::run(|terminal| App::new().run(terminal))

}
