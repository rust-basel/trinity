use anyhow::Context;
use crossterm::event::{Event, KeyCode, KeyModifiers};
use futures::StreamExt;
use ratatui::{DefaultTerminal, Frame};
use tracing::info;
// use synapse::client;

struct App {
    state: String,
}

impl App {
    async fn run(mut self, mut terminal: DefaultTerminal) -> anyhow::Result<()> {
        let mut events = crossterm::event::EventStream::new();
        loop {
            terminal
                .draw(|frame| self.render(frame))
                .context("render frame")?;
            let event = events.next().await;
            match event {
                Some(Ok(Event::Key(key_event)))
                    if key_event.code == KeyCode::Char('c')
                        && key_event.modifiers == KeyModifiers::CONTROL =>
                {
                    return Ok(());
                }
                Some(Ok(ok)) => {
                    self.state = format!("Received {ok:?}");
                }
                Some(Err(err)) => {
                    self.state = format!("Received err! {err:?}");
                    return Err(anyhow::Error::from(err)).context("Receive event");
                }
                None => return Ok(()),
            }
        }
    }
    fn render(&mut self, frame: &mut Frame) {
        frame.render_widget(self.state.as_str(), frame.area());
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    use tracing_subscriber::EnvFilter;

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("echo=trace".parse()?))
        .try_init()
        .map_err(|err| anyhow::anyhow!("set up tracing subscriber: {err}"))?;
    info!("starting up");
    color_eyre::install().map_err(|err| anyhow::anyhow!("set up eyre: {err}"))?;
    let app = App {
        state: String::new(),
    };
    let terminal = ratatui::init();

    app.run(terminal).await.context("run app")?;
    ratatui::restore();
    Ok(())
}
