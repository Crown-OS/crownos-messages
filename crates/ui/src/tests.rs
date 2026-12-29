use crownos_messages_core::model::{Device, DeviceId, DeviceKind, Sharing, ThreadId, Timestamp};
use crownos_messages_core::store::DraftTarget;
use crownos_messages_core::util::time_label::TimeLabels;
use crowntest::TestApp;
use crownui::kit::{Theme, provide_theme};
use crownui::prelude::{component, text};
use jiff::tz::TimeZone;

use crate::state::{Selection, Store};

#[test]
fn a_new_message_does_not_share_a_draft_with_an_open_thread() {
    let thread = ThreadId(5);
    assert_eq!(Selection::Nothing.draft_target(), None);
    assert_eq!(
        Selection::NewMessage.draft_target(),
        Some(DraftTarget::NewMessage)
    );
    assert_eq!(
        Selection::Thread(thread).draft_target(),
        Some(DraftTarget::Thread(thread))
    );
}

#[test]
fn removing_the_selected_device_does_not_select_another_phone() {
    let mut app = TestApp::new(component(|cx| {
        provide_theme(cx, Theme::light());
        let store = Store::new(cx, TimeLabels::at(Timestamp(0), TimeZone::UTC));
        let phone = |index| Device {
            id: DeviceId([index; 32]),
            name: format!("Phone {index}"),
            kind: DeviceKind::Phone,
            connected: true,
            battery: None,
            sharing: Sharing::default(),
        };
        store.devices.set(cx, vec![phone(1), phone(2)]);
        store.device.set(cx, Some(DeviceId([2; 32])));
        assert_eq!(store.current_device(cx), Some(phone(2)));
        store.devices.set(cx, vec![phone(1)]);
        assert_eq!(store.current_device(cx), None);
        text("Messages")
    }));
    app.settle();
    assert!(app.exists(crowntest::text("Messages")));
}
