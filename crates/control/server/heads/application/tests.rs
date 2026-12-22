use std::sync::atomic::{AtomicUsize, Ordering};

use image::{ImageFormat, Rgba, RgbaImage};

use super::*;

/// Knows one account, and counts what it is asked.
#[derive(Default)]
struct Fake {
    asked: AtomicUsize,
    down: bool,
}

const ACCOUNT: Uuid = Uuid::from_u128(0x97260e33_7006_4116_8ec8_c3570a32d366);

#[async_trait]
impl Skins for Fake {
    async fn account(&self, name: &str) -> Result<Option<Uuid>, String> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        if self.down { Err("down".into()) } else { Ok((name == "w_zrd").then_some(ACCOUNT)) }
    }

    async fn skin(&self, _: Uuid) -> Result<Option<Bytes>, String> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        let mut out = std::io::Cursor::new(Vec::new());
        RgbaImage::from_pixel(64, 64, Rgba([1, 2, 3, 255])).write_to(&mut out, ImageFormat::Png).unwrap();
        Ok(Some(out.into_inner().into()))
    }
}

fn service(fake: Fake) -> (Arc<Fake>, Arc<HeadService>, std::path::PathBuf) {
    let folder = std::env::temp_dir().join(format!("demand-heads-{}", Uuid::new_v4()));
    let fake = Arc::new(fake);
    (fake.clone(), Arc::new(HeadService::new(Some(fake), Shelf::new(folder.clone()))), folder)
}

#[tokio::test]
async fn answers_are_kept_also_for_unknown_players() {
    let (fake, service, folder) = service(Fake::default());
    let real = service.head("W_zrd", None).await;
    assert_ne!(real.picture, draw("w_zrd"));
    let nobody = service.head("nobody", None).await;
    assert_eq!(nobody.picture, draw("nobody"));
    let asked = fake.asked.load(Ordering::Relaxed);
    assert_eq!(service.head("w_zrd", Some(ACCOUNT)).await, real);
    assert_eq!(service.head("nobody", None).await, nobody);
    assert_eq!(fake.asked.load(Ordering::Relaxed), asked);
    std::fs::remove_dir_all(folder).unwrap();
}

#[tokio::test]
async fn a_failing_mojang_is_left_alone_and_a_head_is_drawn() {
    let (fake, service, _) = service(Fake { down: true, ..Fake::default() });
    for name in ["w_zrd", "second", "third"] {
        let head = service.head(name, None).await;
        assert_eq!(head.picture, draw(name));
        assert!(head.keep < Duration::from_secs(60));
    }
    assert_eq!(fake.asked.load(Ordering::Relaxed), 1);
}
