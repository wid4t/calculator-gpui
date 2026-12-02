use gpui::{prelude::*, *};

struct Calculator {
    display: String,
    stored_value: Option<f64>,
    pending_operator: Option<char>,
    waiting_for_operand: bool,
}

impl Calculator {
    fn new() -> Self {
        Self {
            display: "0".into(),
            stored_value: None,
            pending_operator: None,
            waiting_for_operand: false,
        }
    }

    fn input_digit(&mut self, digit: char) {
        if self.waiting_for_operand || self.display == "0" {
            self.display.clear();
            self.waiting_for_operand = false;
        }
        self.display.push(digit);
    }

    fn input_decimal(&mut self) {
        if self.waiting_for_operand {
            self.display = "0".into();
            self.waiting_for_operand = false;
        }
        if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    fn choose_operator(&mut self, operator: char) {
        let current = self.display.parse::<f64>().unwrap_or(0.0);
        if let Some(previous) = self.stored_value {
            if let Some(pending) = self.pending_operator {
                self.display = format_number(calculate(previous, current, pending));
            }
        } else {
            self.stored_value = Some(current);
        }
        self.pending_operator = Some(operator);
        self.waiting_for_operand = true;
    }

    fn calculate_result(&mut self) {
        let Some(previous) = self.stored_value else {
            return;
        };
        let Some(operator) = self.pending_operator else {
            return;
        };
        let current = self.display.parse::<f64>().unwrap_or(0.0);
        self.display = format_number(calculate(previous, current, operator));
        self.stored_value = None;
        self.pending_operator = None;
        self.waiting_for_operand = true;
    }

    fn clear(&mut self) {
        self.display = "0".into();
        self.stored_value = None;
        self.pending_operator = None;
        self.waiting_for_operand = false;
    }

    fn button(&mut self, label: &str) {
        if let Some(digit) = label.chars().next().filter(|digit| digit.is_ascii_digit()) {
            self.input_digit(digit);
            return;
        }

        match label {
            "." => self.input_decimal(),
            "+" | "−" | "×" | "÷" => self.choose_operator(label.chars().next().unwrap()),
            "=" => self.calculate_result(),
            "C" => self.clear(),
            _ => {}
        }
    }
}

impl Render for Calculator {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = [
            ["C", "÷", "×", "−"],
            ["7", "8", "9", "+"],
            ["4", "5", "6", "="],
            ["1", "2", "3", "."],
            ["0", "0", "0", "0"],
        ];

        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .bg(rgb(0x1f2937))
            .child(
                div()
                    .w(px(320.0))
                    .rounded_lg()
                    .bg(rgb(0x111827))
                    .p(px(16.0))
                    .child(
                        div()
                            .w_full()
                            .h(px(72.0))
                            .mb(px(12.0))
                            .rounded_md()
                            .bg(rgb(0x374151))
                            .flex()
                            .items_center()
                            .justify_end()
                            .px(px(16.0))
                            .text_3xl()
                            .text_color(rgb(0xf9fafb))
                            .child(self.display.clone()),
                    )
                    .children(buttons.iter().enumerate().map(|(row_index, row)| {
                        div()
                            .flex()
                            .gap(px(8.0))
                            .mb(if row_index == buttons.len() - 1 {
                                px(0.0)
                            } else {
                                px(8.0)
                            })
                            .children(row.iter().map(|label| {
                                let label = *label;
                                let is_operator = matches!(label, "÷" | "×" | "−" | "+" | "=");
                                let is_zero_row = row_index == buttons.len() - 1;
                                let width = if is_zero_row { 70.0 } else { 70.0 };
                                let button_id = format!("button-{row_index}-{label}");
                                div()
                                    .id(SharedString::from(button_id))
                                    .flex()
                                    .justify_center()
                                    .items_center()
                                    .w(px(width))
                                    .h(px(52.0))
                                    .rounded_md()
                                    .bg(if is_operator {
                                        rgb(0xf59e0b)
                                    } else {
                                        rgb(0x4b5563)
                                    })
                                    .text_color(rgb(0xf9fafb))
                                    .text_xl()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |calculator, _, _, _| {
                                        calculator.button(label);
                                    }))
                                    .child(label)
                            }))
                    })),
            )
    }
}

fn calculate(left: f64, right: f64, operator: char) -> f64 {
    match operator {
        '+' => left + right,
        '−' => left - right,
        '×' => left * right,
        '÷' => {
            if right == 0.0 {
                0.0
            } else {
                left / right
            }
        }
        _ => right,
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.8}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

fn main() {
    Application::new().run(|cx| {
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(|_cx| Calculator::new())
        })
        .unwrap();
        cx.activate(true);
    });
}
