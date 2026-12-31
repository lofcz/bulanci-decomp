use super::*;

impl Editor {
    pub(super) fn logic_palette(&self, b: &mut Vec<Button>) {
        b.push(Button::new(
            [596, 91, 193, 25],
            "Shot test    T",
            Cmd::Probe(super::super::probe::Action::Open),
            "Test cover and inspect the objects a shot hits",
        ));
        for (i, kind) in [
            Kind::Zone,
            Kind::Portal,
            Kind::Pipe,
            Kind::Flow,
            Kind::Sentry,
            Kind::Actor,
            Kind::Vampire,
            Kind::Mine,
            Kind::Blue,
            Kind::Red,
            Kind::Flag,
            Kind::Site,
            Kind::Drop,
            Kind::Loot,
        ]
        .into_iter()
        .enumerate()
        {
            let count = kind.list(&self.doc.source).len();
            let y = FIRST + i as i32 * 25 + if i >= 8 { 4 } else { 0 };
            let label = format!("{}   {count}", kind.label());
            let tool = Tool::Logic(kind);
            b.push(
                Button::new(
                    [596, y, 123, 23],
                    label,
                    Cmd::LogicList(kind),
                    "List these objects in Scene",
                )
                .on(count > 0),
            );
            let action = if kind.fixed() {
                "Move"
            } else if matches!(kind, Kind::Portal | Kind::Pipe) {
                "Pair"
            } else if kind == Kind::Actor {
                "Image"
            } else {
                "Add"
            };
            b.push(
                Button::new([723, y, 66, 23], action, Cmd::Tool(tool), tool.hint())
                    .active(self.tool == tool),
            );
        }
        let count = self.doc.full.interactions.opponents.len();
        b.push(Button::new(
            [596, 549, 193, 21],
            format!("Training opponents   {count}"),
            Cmd::Opponents,
            "Configure roaming rivals at free landing points",
        ));
        let has_blocked = self.doc.issues.iter().any(|issue| issue.target.0.marker());
        b.push(
            Button::new(
                [596, 483, 93, 26],
                "Walkable",
                Cmd::Planes,
                "Show navigation areas from the compiler   V",
            )
            .active(self.view.planes),
        );
        b.push(
            Button::new(
                [696, 483, 93, 26],
                "Fit pins",
                Cmd::FitPins,
                "Move blocked pins to the nearest free floor",
            )
            .on(has_blocked),
        );
        for (x, tool, name) in [(596, Tool::Deck, "Platform"), (696, Tool::Ramp, "Ramp")] {
            b.push(
                Button::new([x, 516, 93, 26], name, Cmd::Tool(tool), tool.hint())
                    .active(self.tool == tool),
            );
        }
    }
}
