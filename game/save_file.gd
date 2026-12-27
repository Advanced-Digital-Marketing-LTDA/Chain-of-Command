class_name SaveFile


## Writes beside the old save and then swaps them, so a failed write never destroys it.
static func write(path: String, text: String) -> Error:
	var unfinished := path + ".new"
	var file := FileAccess.open(unfinished, FileAccess.WRITE)
	if file == null:
		return FileAccess.get_open_error()
	file.store_string(text)
	file.flush()
	var error := file.get_error()
	file.close()
	if error != OK:
		return error
	return DirAccess.rename_absolute(unfinished, path)
