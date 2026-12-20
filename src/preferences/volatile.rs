use std::sync::LazyLock;

use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use super::lines::TOOLBAR_PREFERENCE;

const IGNORED: &[&str] = &[
    "*attempt*",
    "*backup*",
    "*build*",
    "*check*",
    "*chosen",
    "*converter*",
    "*count*",
    "*date*",
    "*ever*",
    "*first*",
    "*has*",
    "*impression*",
    "*last*",
    "*migrat*",
    "*mstone*",
    "*next*",
    "*pending*",
    "*prompt*",
    "*schema*",
    "*seen*",
    "*storage*",
    "*totalsearches*",
    "*typewasregistered*",
    "*update*",
    "*used*",
    "*version*",
    "accessibility.typeaheadfind.flashbar",
    "app.*",
    "browser.bookmarks.*",
    "browser.download.panel.shown",
    "browser.engagement.*",
    "browser.laterrun.*",
    "browser.newtabpage.*",
    "browser.pageactions.persistedactions",
    "browser.pagethumbnails.*",
    "browser.privacysegmentation.*",
    "browser.proton.*",
    "browser.region.*",
    "browser.rights.*",
    "browser.safebrowsing.*",
    "browser.search.region",
    "browser.sessionstore.*",
    "browser.shell.*",
    "browser.termsofuse.*",
    "browser.translations.*",
    "browser.urlbar.placeholder*",
    "captchadetection.*",
    "datareporting.*",
    "distribution.*",
    "doh-rollout.*",
    "dom.push.useragentid",
    "extensions.blocklist.*",
    "extensions.colorway-*",
    "extensions.dnr.*",
    "extensions.quarantineddomains.*",
    "extensions.signature*",
    "extensions.systemaddonset",
    "extensions.ui.*",
    "extensions.webextensions.*migrated*",
    "extensions.webextensions.uuids",
    "gecko.handlerservice.*",
    "gfx*",
    "idle.*",
    "media.gmp*",
    "media.hardware-*",
    "media.videocontrols.*",
    "nimbus.*",
    "pdfjs.*",
    "places.*",
    "sanity-test.*",
    "screenshots.browser.component.last-*",
    "services.settings.*",
    "services.sync.*last*",
    "services.sync.*next*",
    "services.sync.clients.*",
    "services.sync.globalscore",
    "sidebar.backup*",
    "signon.*migration*",
    "signon.storage.rust.*",
    "storage.vacuum.*",
    "toolkit.profiles.*",
    "toolkit.startup.*",
    "toolkit.telemetry.*",
    "ui.osk.debug.keyboarddisplayreason",
    "zen.keyboard.shortcuts.version",
    "zen.mods.*last*",
    "zen.mods.*milestone",
    "zen.mods.*observer",
    "zen.session-store.*build*",
    "zen.ui.migration.*",
    "zen.urlbar.*suggestions-learner",
    "zen.welcome-screen.*seen",
    "zen.workspaces.active",
];

static VOLATILE: LazyLock<GlobSet> = LazyLock::new(|| {
    let mut builder = GlobSetBuilder::new();

    for pattern in IGNORED {
        builder.add(
            GlobBuilder::new(pattern)
                .case_insensitive(true)
                .build()
                .expect("valid volatile preference pattern"),
        );
    }

    builder.build().expect("valid volatile preference patterns")
});

pub(super) fn is_volatile(name: &str) -> bool {
    name == TOOLBAR_PREFERENCE || VOLATILE.is_match(name)
}
