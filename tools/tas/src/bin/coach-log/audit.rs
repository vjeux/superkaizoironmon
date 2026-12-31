//! Structured postgame evidence, produced only from the public decision journal.
//! Never treat a selected action as one which actually happened.
#[derive(Debug, Default, PartialEq)]
pub struct Audit {
    pub choices: usize,
    pub our_actions: usize,
    pub foe_actions: usize,
    pub first_reply: Option<String>,
    pub last_reply: Option<String>,
    pub first_drop: Option<(usize, u32, u32)>,
    pub denied: usize,
    pub escape_failures: usize,
}
pub fn audit(text: &str) -> Audit {
    let mut a = Audit::default();
    let mut last_hp = None;
    let mut refused = false;
    for l in text.lines() {
        if l.contains(" USED ")
            || l.contains("APPEARED!")
            || l.contains("GOT AWAY")
            || (l.starts_with("commit\t") && l.split('\t').nth(2) != Some("flee"))
        {
            refused = false;
        }
        if l.starts_with("commit\t") {
            a.choices += 1;
            continue;
        }
        if l.starts_with("battle ") || l.starts_with("wild ") {
            if let Some(h) = l
                .split_once(" HP ")
                .and_then(|(_, part)| part.split_once('/'))
                .and_then(|(x, _)| x.parse::<u32>().ok())
            {
                if let Some(old) = last_hp
                    && h < old
                    && a.first_drop.is_none()
                {
                    a.first_drop = Some((a.choices, old, h));
                }
                last_hp = Some(h);
            }
            continue;
        }
        if l.contains("CAN'T ESCAPE") && !refused {
            // UI rejections can return straight to the prompt without
            // consuming a turn. Count episodes, not repeated taps.
            refused = true;
            a.escape_failures += 1;
        }
        if l.contains("CAN'T USE")
            || l.contains("EFFECT ALLOWS ONLY")
            || l.contains("TAUNT PREVENTS")
        {
            a.denied += 1;
        }
        if let Some((who, m)) = l.split_once(" USED ") {
            let m = m.trim().trim_end_matches('!');
            if who.starts_with("FOE ") || who.starts_with("WILD ") {
                a.foe_actions += 1;
                a.first_reply.get_or_insert_with(|| m.to_owned());
                a.last_reply = Some(m.to_owned());
            } else if who != "THE OLD MAN"
                && !who.is_empty()
                && who
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || b" .-'".contains(&c))
            {
                a.our_actions += 1;
            }
        }
    }
    a
}
impl Audit {
    pub fn report(&self) -> String {
        let outcome = if self.our_actions == 0 && self.foe_actions != 0 {
            "no player use message: check turn order, not move damage"
        } else if self.escape_failures != 0 {
            "check exposure and legal escape resources"
        } else if self.denied != 0 {
            "check rejected commands"
        } else {
            "compare the intended target with the observed result"
        };
        format!(
            "choices={} displayed-use lines: ours={} opposing={} first={:?} last={:?} first HP drop between menus={:?} rejected={} failed escapes={} | {outcome}",
            self.choices,
            self.our_actions,
            self.foe_actions,
            self.first_reply,
            self.last_reply,
            self.first_drop,
            self.denied,
            self.escape_failures
        )
    }
}
#[test]
fn tutorial_and_bind_are_not_own_attacks_or_new_turns() {
    let a = audit(
        "THE OLD MAN USED POK BALL!\nCAN'T ESCAPE!\nWILD KABUTOPS USED FIRE SPIN!\nCAN'T ESCAPE!\nCAN'T ESCAPE!\nCAN'T ESCAPE!",
    );
    assert_eq!((a.our_actions, a.foe_actions, a.escape_failures), (0, 1, 2));
}
#[test]
fn chosen_does_not_mean_executed() {
    let a = audit(
        "battle lab | BAGON L5 HP 18/18\ncommit\t1\tmove3\tattack\nSUPERPOWER\nFOE LANTURN USED OUTRAGE!\nended: lead fainted",
    );
    assert_eq!((a.choices, a.our_actions, a.foe_actions), (1, 0, 1));
    assert!(a.report().contains("check turn order"));
}
#[test]
fn distinguish_loss_of_hp_and_escapes() {
    let a = audit(
        "battle lab | HYPNO L5 HP 25/25\ncommit\t1\tmove1\tattack\nHYPNO USED BRICK BREAK!\nFOE TORKOAL USED SHADOW PUNCH!\nbattle lab | HYPNO L5 HP 1/25\nCAN'T ESCAPE!\nWILD X USED SWIFT!",
    );
    assert_eq!(a.first_drop, Some((1, 25, 1)));
    assert_eq!((a.our_actions, a.escape_failures), (1, 1));
}
