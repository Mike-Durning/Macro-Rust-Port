use anyhow::{Context, anyhow};
use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf, sync::Mutex};
use windows::{
    Win32::{
        Foundation::ERROR_CANCELLED,
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
        },
        UI::Shell::{
            Common::COMDLG_FILTERSPEC, FOLDERID_Desktop, FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM,
            FOS_NOCHANGEDIR, FOS_STRICTFILETYPES, FileOpenDialog, FileSaveDialog, IFileDialog,
            IShellItem, KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderPath,
            SIGDN_FILESYSPATH,
        },
    },
    core::{HRESULT, HSTRING, PWSTR, w},
};

static PICKER: Mutex<()> = Mutex::new(());

pub(super) fn choose(export_name: Option<String>) -> anyhow::Result<Option<PathBuf>> {
    let _guard = PICKER
        .try_lock()
        .map_err(|_| anyhow!("Another profile file dialog is already open."))?;
    // Shell dialogs require a fresh STA thread, independent of Tokio's worker pool.
    std::thread::Builder::new()
        .name("profile-file-dialog".into())
        .spawn(move || choose_on_sta(export_name))?
        .join()
        .map_err(|_| anyhow!("The profile file dialog stopped unexpectedly."))?
}

struct ComApartment;
impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

fn choose_on_sta(export_name: Option<String>) -> anyhow::Result<Option<PathBuf>> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok()?;
    }
    let _apartment = ComApartment;
    let saving = export_name.is_some();
    let clsid = if saving {
        FileSaveDialog
    } else {
        FileOpenDialog
    };
    let dialog: IFileDialog = unsafe { CoCreateInstance(&clsid, None, CLSCTX_INPROC_SERVER)? };
    unsafe {
        dialog.SetOptions(
            dialog.GetOptions()?
                | FOS_FORCEFILESYSTEM
                | FOS_STRICTFILETYPES
                | FOS_NOCHANGEDIR
                | FOS_DONTADDTORECENT,
        )?;
        dialog.SetFileTypes(&[COMDLG_FILTERSPEC {
            pszName: w!("Profile JSON"),
            pszSpec: w!("*.json"),
        }])?;
        dialog.SetDefaultExtension(w!("json"))?;
        dialog.SetTitle(if saving {
            w!("Export profile")
        } else {
            w!("Import profile")
        })?;
        let desktop = take_path(SHGetKnownFolderPath(
            &FOLDERID_Desktop,
            KF_FLAG_DEFAULT,
            None,
        )?);
        let folder: IShellItem =
            SHCreateItemFromParsingName(&HSTRING::from(desktop.as_os_str()), None)?;
        dialog.SetFolder(&folder)?;
        if let Some(name) = export_name {
            dialog.SetFileName(&HSTRING::from(name))?;
        }
        match dialog.Show(None) {
            Ok(()) => (),
            Err(error) if error.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => {
                return Ok(None);
            }
            Err(error) => return Err(error).context("Could not show the profile file dialog"),
        }
        Ok(Some(take_path(
            dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?,
        )))
    }
}

// Both Shell path APIs allocate strings with COM's task allocator.
fn take_path(value: PWSTR) -> PathBuf {
    let path = PathBuf::from(OsString::from_wide(unsafe { value.as_wide() }));
    unsafe {
        CoTaskMemFree(Some(value.0.cast()));
    }
    path
}
