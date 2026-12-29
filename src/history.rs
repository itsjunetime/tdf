use std::{
	collections::HashMap,
	fs,
	io::ErrorKind,
	path::{Path, PathBuf}
};

use bitcode::{Decode, Encode};
use dirs::config_dir;

use crate::WrappedErr;

#[derive(Debug, Decode, Encode, Default)]
pub struct DocumentHistory {
	pub last_pages_opened: HashMap<String, usize>
}

impl DocumentHistory {
	pub fn load() -> Result<Self, WrappedErr> {
		let path = Self::history_path()?;
		Self::load_from_path(&path)
	}

	pub fn save(&self) -> Result<(), WrappedErr> {
		let path = Self::history_path()?;
		self.save_to_path(&path)
	}

	fn load_from_path(path: &Path) -> Result<Self, WrappedErr> {
		let data = match fs::read(path) {
			Ok(data) => data,
			Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
			Err(e) =>
				return Err(WrappedErr(
					format!("Failed to read history file '{}': {e}", path.display()).into()
				))
		};
		bitcode::decode(&data).map_err(|e| {
			WrappedErr(format!("Failed to decode history file '{}': {e}", path.display()).into())
		})
	}

	fn save_to_path(&self, path: &Path) -> Result<(), WrappedErr> {
		if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
			fs::create_dir_all(parent).map_err(|e| {
				WrappedErr(
					format!(
						"Failed to create history directory '{}': {e}",
						parent.display()
					)
					.into()
				)
			})?;
		}
		fs::write(path, bitcode::encode(self)).map_err(|e| {
			WrappedErr(format!("Failed to write history file '{}': {e}", path.display()).into())
		})
	}

	fn history_path() -> Result<PathBuf, WrappedErr> {
		config_dir()
			.map(|p| p.join("tdf.history.bin"))
			.ok_or_else(|| WrappedErr("Could not determine history directory".into()))
	}
}

#[cfg(test)]
mod tests {
	use std::fs;

	use tempfile::tempdir;

	use super::*;

	#[test]
	fn default_history() {
		let history = DocumentHistory::default();
		assert!(history.last_pages_opened.is_empty());
	}

	#[test]
	fn history_serialization() {
		let mut history = DocumentHistory::default();
		history
			.last_pages_opened
			.insert("/path/to/file1.pdf".to_string(), 5);
		history
			.last_pages_opened
			.insert("/path/to/file2.pdf".to_string(), 10);

		let encoded = bitcode::encode(&history);
		let deserialized: DocumentHistory = bitcode::decode(&encoded).unwrap();

		assert_eq!(
			deserialized.last_pages_opened.get("/path/to/file1.pdf"),
			Some(&5)
		);
		assert_eq!(
			deserialized.last_pages_opened.get("/path/to/file2.pdf"),
			Some(&10)
		);
	}

	#[test]
	fn history_save_and_load_with_temp_dir() {
		let temp_dir = tempdir().unwrap();
		let history_path = temp_dir.path().join("tdf.history.bin");

		let mut history = DocumentHistory::default();
		history
			.last_pages_opened
			.insert("/test/file.pdf".to_string(), 42);

		history.save_to_path(&history_path).unwrap();
		let loaded_history = DocumentHistory::load_from_path(&history_path).unwrap();

		assert_eq!(
			loaded_history.last_pages_opened.get("/test/file.pdf"),
			Some(&42)
		);
	}

	#[test]
	fn load_missing_file_returns_default() {
		let temp_dir = tempdir().unwrap();
		let history_path = temp_dir.path().join("nonexistent.history.bin");

		let loaded_history = DocumentHistory::load_from_path(&history_path).unwrap();
		assert!(loaded_history.last_pages_opened.is_empty());
	}

	#[test]
	fn load_with_invalid_binary() {
		let temp_dir = tempdir().unwrap();
		let history_path = temp_dir.path().join("tdf.history.bin");

		fs::write(&history_path, b"invalid binary data").unwrap();

		let err = DocumentHistory::load_from_path(&history_path).unwrap_err();
		assert!(
			err.to_string()
				.contains(&history_path.display().to_string())
		);
	}

	#[test]
	fn history_with_empty_file() {
		let temp_dir = tempdir().unwrap();
		let history_path = temp_dir.path().join("tdf.history.bin");

		fs::write(&history_path, b"").unwrap();

		let err = DocumentHistory::load_from_path(&history_path).unwrap_err();
		assert!(
			err.to_string()
				.contains(&history_path.display().to_string())
		);
	}
}
