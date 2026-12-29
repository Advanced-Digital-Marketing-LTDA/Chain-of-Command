class_name PostChoice
extends CanvasLayer

signal chosen(post: String)


func _ready() -> void:
	Ui.background(self)
	var stack := Ui.panel(self, Control.PRESET_CENTER)
	stack.add_child(Ui.label("Summa, 17 December 1939", &"TitleLabel"))
	stack.add_child(Ui.paragraph("The Soviet attack on the Finnish line begins today and lasts six days. Choose your Post.", 560.0))
	stack.add_child(Ui.button("Squad Leader", chosen.emit.bind("squad_leader")))
	stack.add_child(Ui.paragraph("Fight in first person with a Finnish M/27 rifle, and lead one squad of that platoon. The Platoon Leader shouts your Orders, or sends a Runner.", 560.0, &"QuietLabel"))
	stack.add_child(Ui.button("Platoon Leader", chosen.emit.bind("platoon_leader")))
	stack.add_child(Ui.paragraph("Lead 38 men, from the tree line to anywhere on the map. Obey the Order you were given, improvise, or refuse. You can switch between the three Posts at any time.", 560.0, &"QuietLabel"))
	stack.add_child(Ui.button("Branch General", chosen.emit.bind("general")))
	stack.add_child(Ui.paragraph("Command the sector around that platoon from the map: six companies, their reserves and the guns. You see only Reports, which can be late, wrong or lost.", 560.0, &"QuietLabel"))
