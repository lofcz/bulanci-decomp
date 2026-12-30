local engine = require("@engine")

function BuildPage(language)
    engine.add_child(engine.set_text_colors(engine.create_label(30, 30, "1981-1983", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 30, "Rozvoj bulánčí poezie a prózy.", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(30, 50, "1982-1985", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 50, "Hospodářská krize. Začíná se projevovat nedostatek základních potravin a léků.\nVelkou ranou pro bulánčí rasu je rovněž epidemie husího moru.", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(30, 83, "12. 7. 1986", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 83, "Zavraždění prezidenta. V noci z 11. na 12.\nčervence je zavražděn umírněný vůdce Bulánků\nŽezlík. Vlády se pokouší zmocnit fanatický\ngenerál Pfühl, jež hlásá nadřazenost rasy s\nbílým draným peřím.", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(30, 158, "18. 7. 1986", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(100, 158, "Druhá polštářová válka. Rozpoutává se druhá,\nmnohem krutější a zákeřnější válka. Válka mezi\nBulánky samotnými. Na všech frontách dochází k\nvelkým ztrátám, které plodí stále větší nenávist,\nroztáčející nekonečnou spirálu krvelačné pomsty.\nHeslo \"Oko za oko\" zasadilo tehdy kořeny tomu,\nže se bulánčí rody dodnes neusmířily.", 1, 65711))
    engine.add_child(engine.create_movie_view(30, 266, 65652, 77826, 77827))
    engine.add_child(engine.create_movie_view(350, 90, 65605, 77824, 77825))
    engine.add_child(engine.set_text_colors(engine.create_label(206, 276, "24. 8. 1988", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(276, 276, "Olympijské hry. Bulánek Mazlík získává zlatou\nmedaili v letních olympijských hrách za střelbu\nna pohyblivý cíl. Na nějakou dobu tato událost\nsjednocuje znesvářené rody.", 1, 65711))
    engine.add_child(engine.set_text_colors(engine.create_label(206, 335, "20. 3. 1992", 1, 65711), 2, {0, 16777215}))
    engine.add_child(engine.create_label(276, 335, "První transfuze. Bulánkovi Kapslíkovi je\nprovedena první úspěšná transfuze peří.", 1, 65711))
    return 0
end
