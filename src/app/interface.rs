use crossterm::{
    Command,
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode}
};
use std::io::{stdout, Error, Stdout};
use ratatui::{
    Terminal, backend::CrosstermBackend, layout::{Constraint, Direction, Layout}, style::{Color, Modifier, Style}, text::{Span, Line}, widgets::{Block, BorderType, Borders, Padding, Paragraph, Row, Table, TableState, Widget, canvas::{Canvas, Line as CanvasLine, Map, MapResolution, Points}},
};

// Internal imports
pub mod coordinates;
use coordinates::LongLatCoordinates;

use crate::app::{SatelliteState, SearchState};

/// Interface, draws the app
pub struct Interface{
    terminal: Terminal<CrosstermBackend<Stdout>>,
    table_state: TableState,
    visible_rows: usize,
}


impl Interface{
    pub fn new() -> Result<Self, Error>{
        enable_raw_mode()?;
        Self::enter_alternate_screen()?;
        let backend = CrosstermBackend::new(stdout());
        let mut terminal = Terminal::new(backend)?;
        terminal.hide_cursor()?;
        let mut table_state = TableState::default();
        table_state.select(Some(0));
        let visible_rows = 0;
        Ok(Interface { terminal, table_state , visible_rows})
    }

    pub fn terminate(&mut self) -> Result<(), Error>{
        Self::leave_alternate_screen()?;
        disable_raw_mode()?;
        self.terminal.show_cursor()?;
        Ok(())
    }

    /// Get the number of rows that can be displayed on the table
    pub fn get_visible_rows(&self)-> usize{
        self.visible_rows
    }


    pub fn set_selected_row(&mut self, index:usize){
        self.table_state.select(Some(index));
    }

    // region drawing
    pub fn draw(&mut self, tracked_positions: Vec<SatelliteState>,  history: &[LongLatCoordinates], current_page:usize, nb_pages:usize, search_state: SearchState, footprint: &Vec<LongLatCoordinates>, footprint_angle_rad: f64, radar_angle_deg: f64) -> Result<(), Error>{

        self.terminal.draw(|frame| {
            let area = frame.area();

            // Split layout : main and status
            let root_layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(0), Constraint::Length(1)])
                .split(area);

            // Main part
            let outer_layout  = Layout::default()
                .direction(Direction::Horizontal)
                .margin(1)
                .constraints(vec![Constraint::Percentage(70), Constraint::Length(1), Constraint::Percentage(30)]) // Length 1 is a spacer
                .split(root_layout[0]);

            let inner_layer = Layout::default()
                .direction(Direction::Vertical)
                .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(outer_layout[2]);

            self.visible_rows = (inner_layer[0].height as usize).saturating_sub(7);

            let current_selection = self.table_state.selected().unwrap_or(0).min(tracked_positions.len().saturating_sub(1));

            // Position of the selected satellite to print "🛰️"
            let pos = if tracked_positions.is_empty(){
                LongLatCoordinates::default()
            } else {
                tracked_positions[current_selection].pos
            };

            let canvas = Self::get_map_canvas(&tracked_positions, history, current_selection, &footprint, footprint_angle_rad, radar_angle_deg);
            let page_number:usize = current_page.saturating_add(1);
            let infos = Self::get_table(&tracked_positions, page_number, nb_pages);
            let zoomed_map = Self::get_zoomed_canvas(pos);
            let status_line = Self::get_status_bar(search_state);

            frame.render_widget(Paragraph::new(status_line), root_layout[1]);
            frame.render_widget(canvas, outer_layout[0]);
            frame.render_stateful_widget(infos, inner_layer[0], &mut self.table_state);
            frame.render_widget(zoomed_map, inner_layer[1]);
        })?;
        Ok(())
    }


    /// Status bar informations
    fn get_status_bar<'a>(search_state: SearchState<'a>) -> Line<'a> {
        if search_state.is_searching {
            Line::from(vec![
                Span::styled(
                    "/",
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                ),
                Span::raw(search_state.query),
                Span::styled("█", Style::default().fg(Color::Yellow)),
            ])
        } else if !search_state.query.is_empty() {
            Line::from(Span::raw(format!(
                " Searching : \"{}\"  |  / : search  |  Esc : clean filter ",
                search_state.query
            )))
        } else {
            Line::from(Span::raw(
                " / : Search  |  Ctrl+Q : quit ",
            ))
        }
    }

    /// Construct the table with satellites informations
    fn get_table(data: &[SatelliteState], current_page:usize, nb_pages:usize) -> Table<'static>{

        let rows:Vec<_> = data.iter().map(|target| Row::new(
            [
            target.name.clone(),
            format!("{:.2}",target.pos.longitude),
            format!("{:.2}",target.pos.latitude),
            ])
        ).collect();

        let widths = [
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ];
        Table::new(rows, widths)
            .block(Block::default()
                .title(format!(" Satellites Menu - {}/{} ", current_page, nb_pages.max(1)))
                .padding(Padding::uniform(1))
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded))

            .column_spacing(1)
            .header(
                Row::new(vec!["Name","Longitude", "Latitude"])
                .style(Style::default().add_modifier(Modifier::BOLD))
                .bottom_margin(1)

            )
            // The selected row, column, cell and its content can also be styled.
            .row_highlight_style(Style::new().reversed())
            .highlight_symbol(">>")

    }


    /// Top right part, focus on the selected satellite
    fn get_zoomed_canvas(pos:LongLatCoordinates) -> impl Widget{
        let zoom_space = 20.0;
        Canvas::default()
            .block(Block::default()
                .title(" Zoom ")
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
            )
            .x_bounds([pos.longitude - zoom_space, pos.longitude + zoom_space])
            .y_bounds([pos.latitude - zoom_space*0.5, pos.latitude + zoom_space*0.5])
            .paint(move |ctx| {
                ctx.draw(&Map{
                    color: Color::White,
                    resolution: MapResolution::High,
                });

                ctx.print(pos.longitude, pos.latitude, "🛰️");
            })

    }

    /// Build footprint segments while skipping antimeridian jumps
    fn get_footprint(footprint: &[LongLatCoordinates]) -> Vec<CanvasLine> {
        footprint
            .windows(2)
            .filter_map(|w| {
                let p1 = w[0];
                let p2 = w[1];
                if (p1.longitude - p2.longitude).abs() > 180.0 {
                    return None;
                }
                Some(CanvasLine {
                    x1: p1.longitude,
                    y1: p1.latitude,
                    x2: p2.longitude,
                    y2: p2.latitude,
                    color: Color::Green,
                })
            })
            .collect()
    }

    /// Compute the rotating radar ray from the selected satellite to its footprint edge
    fn get_radar_beam(origin: LongLatCoordinates,footprint_angle_rad: f64,radar_angle_deg: f64) -> Option<CanvasLine> {
        let phi_0 = origin.latitude.to_radians();
        let lambda_0 = origin.longitude.to_radians();
        let theta = radar_angle_deg.to_radians();

        let lat_rad = (phi_0.sin() * footprint_angle_rad.cos() + phi_0.cos() * footprint_angle_rad.sin() * theta.cos())
            .clamp(-1.0, 1.0)
            .asin();
        let d_lon = (theta.sin() * footprint_angle_rad.sin() * phi_0.cos())
            .atan2(footprint_angle_rad.cos() - phi_0.sin() * lat_rad.sin());
        let mut lon_deg = (lambda_0 + d_lon).to_degrees();
        if lon_deg > 180.0 {
            lon_deg -= 360.0;
        } else if lon_deg < -180.0 {
            lon_deg += 360.0;
        }
        if (origin.longitude - lon_deg).abs() > 180.0 {
            return None;
        }
        Some(CanvasLine {
            x1: origin.longitude,
            y1: origin.latitude,
            x2: lon_deg,
            y2: lat_rad.to_degrees(),
            color: Color::Green,
        })
    }

    /// Big map construction
    fn get_map_canvas<'a>(tracked_positions: &'a [SatelliteState], history: &'a [LongLatCoordinates], current_selection: usize, footprint: &'a [LongLatCoordinates], footprint_angle_rad: f64, radar_angle_deg: f64) -> impl Widget + 'a{
        Canvas::default()
                .block(Block::default()
                    .title(" Orbital Tracker - Radar 2D ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                )
                .x_bounds([-180.0, 180.0])
                .y_bounds([-90.0, 90.0])
                .paint(move |ctx| {
                    // 1. Draw World Map as background
                    ctx.draw(&Map {
                        color: Color::White,
                        resolution: MapResolution::High,
                    });

                    let coords_tuples : Vec<(f64,f64)> = history
                        .iter()
                        .map(|coord| (coord.longitude, coord.latitude))
                        .collect();

                    ctx.draw(&Points{
                        coords: &coords_tuples,
                        color:Color::Blue
                    });

                    for line in Self::get_footprint(footprint) {
                        ctx.draw(&line);
                    }

                    for target in tracked_positions {
                        ctx.print(
                            target.pos.longitude,
                            target.pos.latitude,
                            ratatui::text::Span::styled("+", Style::new().fg(Color::Yellow)),
                        );
                    }
                    if !tracked_positions.is_empty() {
                        let pos = tracked_positions[current_selection].pos;
                        if let Some(beam) = Self::get_radar_beam(pos, footprint_angle_rad, radar_angle_deg) {
                            ctx.draw(&beam);
                        }
                        ctx.print(pos.longitude, pos.latitude, "🛰️");
                    }
                })

        }

    // region system handling
    pub fn enter_alternate_screen() -> Result<(), Error>{
        Self::execute_command(EnterAlternateScreen)?;
        Ok(())
    }

    pub fn leave_alternate_screen()->Result<(), Error>{
        Self::execute_command(LeaveAlternateScreen)?;
        Ok(())
    }
    pub fn execute_command<T: Command>(command: T)-> Result<(), Error>{
        execute!(stdout(), command)?;
        Ok(())
    }

}

impl Drop for Interface{
    fn drop(&mut self){
        let _= self.terminate();
    }
}