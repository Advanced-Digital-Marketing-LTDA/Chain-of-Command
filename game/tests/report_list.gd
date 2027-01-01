extends "res://tests/playtest.gd"
## Checks over Reports that are made up that the list shows the newest first, never writes out more of them than
## the player asked for, and holds back none. It prints the number that everything is drawn from, to run it again.

const TRIES := 40
const MINUTES_A_DAY := 1440

var _list: ReportList


func _init() -> void:
	randomize()
	war_seed = OS.get_environment("REPORTS_SEED").to_int() if OS.has_environment("REPORTS_SEED") else randi()


func play() -> void:
	print("Drawn from REPORTS_SEED=", war_seed)
	WarText.units = ["1st Company", "2nd Company", "3rd Company"]
	_list = ReportList.new(300.0)
	root.add_child(_list)
	var held := {"order": true, "button": true, "more": true, "kept": true, "all": true, "new": true, "over": true}
	for count in _counts():
		var reports := _some_reports(count)
		_list.start_over()
		_list.show_reports({}, reports)
		var most := ReportList.STEP
		held.order = held.order and _shown() == _newest(reports, most)
		held.button = held.button and _buttons() == (1 if count > most else 0)
		while _button():
			var before := _list.get_children().slice(0, -1)
			_button().pressed.emit()
			most += ReportList.STEP
			held.more = held.more and _shown() == _newest(reports, most)
			held.button = held.button and _buttons() == (1 if count > most else 0)
			held.kept = held.kept and before == _list.get_children().slice(0, before.size())
			if most > count + ReportList.STEP:
				break
		held.all = held.all and _shown() == _newest(reports, count)
		_list.show_reports({}, reports.slice(1))
		var without := _shown()
		_list.show_reports({}, reports)
		held.new = held.new and without == _newest(reports.slice(1), most) and _shown() == _newest(reports, most)
		_list.start_over()
		_list.show_reports({}, reports)
		held.over = held.over and _shown() == _newest(reports, ReportList.STEP)
	check(held.order, "the list starts with the newest Reports, the newest first")
	check(held.button, "there is one button while older Reports are left, and none after that")
	check(held.more, "each press shows the next older ones too")
	check(held.kept, "and doesn't write out again what was there")
	check(held.all, "every Report can be read, and then there is no button left")
	check(held.new, "the player sees as many as before when another Report comes in")
	check(held.over, "another War starts with the newest only")
	_list.queue_free()


## Around each number of Reports where the button comes or goes, and any other.
func _counts() -> Array[int]:
	var counts: Array[int] = [0, 1]
	for pages in range(1, 4):
		for off in [-1, 0, 1]:
			counts.append(pages * ReportList.STEP + off)
	for _try in TRIES:
		counts.append(randi_range(0, 6 * ReportList.STEP))
	return counts


## Reports in any order, each of which comes in at its own minute of one day, so that the clock tells them apart.
func _some_reports(count: int) -> Array[Dictionary]:
	var minutes := range(MINUTES_A_DAY)
	minutes.shuffle()
	var reports: Array[Dictionary] = []
	for number in count:
		reports.append({
			"unit": randi_range(0, WarText.units.size() - 1),
			"written_at": randi_range(0, MINUTES_A_DAY - 1) * 60,
			"arrives_at": minutes[number] * 60,
			"carrier": WarText.CARRIERS.keys().pick_random(),
			"read_claim": WarText.CLAIMS.keys().pick_random(),
			"read_losses": randi_range(0, 50),
			"read_enemies": {},
			"contradicts": randf() < 0.3,
		})
	return reports


## When the newest of these came in, at most this many of them.
func _newest(reports: Array[Dictionary], most: int) -> Array[String]:
	var times := reports.map(func(report: Dictionary) -> int: return report.arrives_at)
	times.sort()
	times.reverse()
	var clocks: Array[String] = []
	clocks.assign(times.slice(0, most).map(WarText.clock))
	return clocks


## When the Reports on the list came in, from the top down.
func _shown() -> Array[String]:
	var clocks: Array[String] = []
	for line in _list.get_children():
		if line is Label and "here at " in line.text:
			clocks.append(line.text.get_slice("here at ", 1))
	return clocks


func _button() -> Button:
	return _list.get_child(-1) as Button


func _buttons() -> int:
	return _list.get_children().filter(func(line: Node) -> bool: return line is Button).size()
