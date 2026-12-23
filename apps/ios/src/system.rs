//! What only Apple's frameworks can do.

use std::path::Path;

use objc2_avf_audio::{AVAudioSession, AVAudioSessionCategoryPlayback};
use objc2_foundation::{NSNumber, NSString, NSURL, NSURLIsExcludedFromBackupKey};

/// Lets music play with the screen off, and with the switch on the side set to silent.
pub fn play_in_background() {
    // SAFETY: The shared session may be used from every thread, and the category is Apple's own.
    let result = unsafe {
        match AVAudioSessionCategoryPlayback {
            Some(category) => AVAudioSession::sharedInstance().setCategory_error(category),
            None => return,
        }
    };
    if let Err(error) = result {
        tracing::warn!(error = %error, "ios.audio.category.failed");
    }
}

/// Keeps a folder out of the backups, which would otherwise hold everything the server has.
pub fn leave_out_of_backups(folder: &Path) {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&folder.to_string_lossy()));
    // SAFETY: The key takes a boolean number.
    let result = unsafe {
        url.setResourceValue_forKey_error(
            Some(&NSNumber::new_bool(true)),
            NSURLIsExcludedFromBackupKey,
        )
    };
    if let Err(error) = result {
        tracing::warn!(error = %error, "ios.backup.exclude.failed");
    }
}
