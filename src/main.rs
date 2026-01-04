use iced::widget::{button, column, row, text, container, center};
use iced::{Element, Length, Theme, Subscription, keyboard, event};

fn main() -> iced::Result {
    iced::application("Halo Calculator", Calculator::update, Calculator::view)
        .theme(|_| Theme::Dark)
        .window_size((300.0, 450.0)) // Taller for the new row
        .subscription(Calculator::subscription) // Connect the listener
        .run()
}

struct Calculator {
    display_value: String,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            display_value: String::from("0"),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Pressed(char),
    Calculate,
    Clear,
    Backspace,
}

impl Calculator {
    fn update(&mut self, message: Message) {
        match message {
            Message::Pressed(c) => {
                // Prevent typing if there is an existing Error
                if self.display_value == "Error" {
                    self.display_value = c.to_string();
                } else if self.display_value == "0" {
                    self.display_value = c.to_string();
                } else {
                    self.display_value.push(c);
                }
            }
            Message::Clear => {
                self.display_value = String::from("0");
            }
            Message::Backspace => {
                // If length is 1, reset to 0. Otherwise pop the char.
                if self.display_value.len() <= 1 || self.display_value == "Error" {
                    self.display_value = String::from("0");
                } else {
                    self.display_value.pop();
                }
            }
            Message::Calculate => {
                let mut context = fend_core::Context::new();
                match fend_core::evaluate(&self.display_value, &mut context) {
                    Ok(res) => self.display_value = res.get_main_result().to_string(),
                    Err(_) => self.display_value = String::from("Error"),
                }
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let screen = container(
            text(&self.display_value).size(40)
        )
        .padding(20)
        .width(Length::Fill)
        .align_x(iced::alignment::Horizontal::Right);

        // ROW 0: The Functional Row (Clear, Backspace)
        let row_0 = row![
            button(center(text("C").size(20)))
                .width(Length::Fill)
                .on_press(Message::Clear)
                .style(button::danger), // Red color for Clear
            
            button(center(text("<").size(20))) // Backspace Symbol
                .width(Length::Fill)
                .on_press(Message::Backspace)
                .style(button::secondary), // Grey color
        ].spacing(10);

        let row_1 = row![
            calc_button('7'), calc_button('8'), calc_button('9'), calc_button('/')
        ].spacing(10);

        let row_2 = row![
            calc_button('4'), calc_button('5'), calc_button('6'), calc_button('*')
        ].spacing(10);

        let row_3 = row![
            calc_button('1'), calc_button('2'), calc_button('3'), calc_button('-')
        ].spacing(10);

        let row_4 = row![
            calc_button('.'), // Added Decimal point
            calc_button('0'),
            button(center(text("=").size(25)))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(button::primary)
                .on_press(Message::Calculate),
            calc_button('+')
        ].spacing(10);

        let content = column![screen, row_0, row_1, row_2, row_3, row_4]
            .spacing(10)
            .padding(20);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    // --- NEW: THE OS LISTENER ---
    // This function runs in the background and converts OS events into Messages
    fn subscription(&self) -> Subscription<Message> {
        iced::event::listen_with(|event, _status, _window| {
            match event {
                // Listen for Keyboard Press events
                event::Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => {
                    match key {
                        keyboard::Key::Named(keyboard::key::Named::Enter) => Some(Message::Calculate),
                        keyboard::Key::Named(keyboard::key::Named::Backspace) => Some(Message::Backspace),
                        keyboard::Key::Character(c) => {
                            // Only allow valid math characters
                            if "1234567890+-*/.".contains(c.as_str()) {
                                // Convert the string slice to a char
                                c.as_str().chars().next().map(Message::Pressed)
                            } else {
                                None
                            }
                        }
                        _ => None,
                    }
                }
                _ => None,
            }
        })
    }
}

fn calc_button(label: char) -> Element<'static, Message> {
    button(center(text(label).size(25)))
        .width(Length::Fill)
        .height(Length::Fill)
        .on_press(Message::Pressed(label))
        .into()
}