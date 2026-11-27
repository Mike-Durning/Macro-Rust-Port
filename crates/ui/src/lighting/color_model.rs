use super::color_value::ColorFormat;
use leptos::prelude::*;

/// Device adapters supply values and completed edits; fields never access device state.
#[derive(Clone, Copy)]
pub struct ColorControl {
    pub id: &'static str,
    pub value: Signal<Option<String>>,
    pub editable: Signal<bool>,
    pub on_change: Callback<String>,
}

impl ColorControl {
    pub fn display(self, format: ColorFormat) -> String {
        self.value.with(|hex| {
            hex.as_deref()
                .map(|hex| format.display(hex))
                .unwrap_or_else(|| {
                    if self.editable.get() {
                        String::new()
                    } else {
                        "—".into()
                    }
                })
        })
    }

    pub fn commit(self, hex: String) {
        let Some(hex) = ColorFormat::Hex.normalize(&hex) else {
            return;
        };
        if self.editable.get_untracked()
            && !self.value.with_untracked(|old| {
                old.as_deref()
                    .is_some_and(|old| old.eq_ignore_ascii_case(&hex))
            })
        {
            self.on_change.run(hex);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picker_and_following_code_blur_commit_one_normalized_edit() {
        Owner::new().with(|| {
            let value = RwSignal::new(None::<String>);
            let edits = RwSignal::new(Vec::<String>::new());
            let control = ColorControl {
                id: "test-color",
                value: Signal::derive(move || value.get()),
                editable: Signal::derive(|| true),
                on_change: Callback::new(move |hex: String| {
                    edits.update(|edits| edits.push(hex.clone()));
                    value.set(Some(hex));
                }),
            };
            control.commit("#6fa8ff".into());
            control.commit("#6FA8FF".into());
            control.commit("#12".into());
            assert_eq!(edits.get_untracked(), vec!["#6FA8FF"]);
            assert_eq!(control.display(ColorFormat::Rgb), "111,168,255");
        });
    }

    #[test]
    fn readonly_color_cannot_mutate_the_device() {
        Owner::new().with(|| {
            let edits = RwSignal::new(0);
            let control = ColorControl {
                id: "readonly-color",
                value: Signal::derive(|| None),
                editable: Signal::derive(|| false),
                on_change: Callback::new(move |_| edits.update(|n| *n += 1)),
            };
            control.commit("#FF0000".into());
            assert_eq!(edits.get_untracked(), 0);
            assert_eq!(control.display(ColorFormat::Hex), "—");
        });
    }
}
