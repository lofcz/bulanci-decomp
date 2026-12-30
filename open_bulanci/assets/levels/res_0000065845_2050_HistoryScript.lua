local engine = require("@engine")

function BuildPage(language)
    engine.add_child(engine.set_text_colors(engine.create_label(30, 30, "7. 7. 1993", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 30, "Památný den. První Bulánek se prochází po měsíci. \"Cítil jsem se lehký,\njako pírko\", prohlašuje po svém návratu astronaut Uhlík. ", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(30, 63, "8. 11. 1993", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 63, "Převratný vynález. Bratři Čmelíkové, specialisté na genetiku a rozmnožování,\nsestrojují první plně automatizovanou dračku peří.", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(30, 96, "1994", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 96, "Populační exploze. Hojné využívání dračky peří\nvede k enormnímu nárůstu bulánčí populace.\nZáhy se však u takto narozených Bulánků\nprojevuje genetická vada řeči, a proto je\ndalší velkovýroba zastavena.", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(30, 170, "23. 2. 1995", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 170, "Archeologický nález. Poblíž slovenské obce\nVankúšov jsou nalezeny ostatky Bulánčího\nlovce z doby bronzové. Tento nečekaný objev\npodává nezvratný a zároveň zneklidňující důkaz,\nže bulánčí kultura má mnohem hlubší kořeny,\nnež se vědci domnívali.", 1, 65711))
    engine.add_child(engine.create_movie_view(30, 266, 65590, 77830, 77831))
    engine.add_child(engine.create_movie_view(350, 90, 65613, 77828, 77829))
    engine.add_child(engine.set_text_colors(engine.create_label(206, 276, "5. 5. 1995", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(276, 276, "Výročí vzpoury. U příležitosti 20. výročí\nBulánčí vzpoury je uspořádána malá slavnostní\nvzpoura, která přerůstá v ničivý pochod ulicemi.\nIncident musí nakonec řešit pořádková policie.", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(206, 335, "1995 - 1998", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(276, 335, "Zlatá léta. Období svobody, nespoutaných\nvečírků, květin a pestrobarevného povlečení.\nVšichni vybízejí ke vzájemné lásce a toleranci\nve snaze vytvořit lepší svět.", 1, 65711))
    return 0
end
