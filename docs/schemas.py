"""Draws the diagrams of the guide: python3 docs/schemas.py writes docs/img/<name>.<lang>.svg

A box is (name, column, row, kind, [French lines], [English lines], rows it covers).
An arrow is (from, to, French label, English label).
"""
from html import escape
from pathlib import Path

W, GAP, ROW, SPACE, PAD = 240, 40, 88, 44, 14  # box, gap between columns, row, gap between rows, border
FILL = dict(act='#d9e7fb', q='#ffe9a8', bad='#fbd5cf', good='#cfeedd', neu='#f1ecdf', step='#fffdf8', dark='#2b2d38')


def draw(boxes, arrows, lang):
    place, out = {}, []
    for name, col, row, kind, fr, en, *rows in boxes:
        n = rows[0] if rows else 1
        place[name] = (PAD + col * (W + GAP), PAD + row * (ROW + SPACE), n * ROW + (n - 1) * SPACE, kind, [fr, en][lang])
    wide = max(x + W for x, *_ in place.values()) + PAD
    high = max(y + h for _, y, h, *_ in place.values()) + PAD
    for a, b, *text in arrows:
        (ax, ay, ah, *_), (bx, by, bh, *_) = place[a], place[b]
        if ay < by + bh and by < ay + ah:  # side by side
            y = max(ay, by) + min(ah, bh) / 2
            line = [(ax + W, y), (bx - 3, y)] if ax < bx else [(ax, y), (bx + W + 3, y)]
            tx, ty = (line[0][0] + line[1][0]) / 2, y - 7
        elif ay < by:  # down
            mid = by - SPACE / 2
            line = [(ax + W / 2, ay + ah), (ax + W / 2, mid), (bx + W / 2, mid), (bx + W / 2, by - 3)]
            tx, ty = bx + W / 2 + 22, by - 9
        else:  # up
            line = [(ax + W / 2, ay), (bx + W / 2, by + bh + 3)]
            tx, ty = 0, 0
        out.append('<path d="M' + 'L'.join(f'{x} {y}' for x, y in line) + '" class="l"/>')
        if text:
            out.append(f'<text x="{tx}" y="{ty}" class="t">{escape(text[lang])}</text>')
    for x, y, h, kind, lines in place.values():
        out.append(f'<rect x="{x}" y="{y}" width="{W}" height="{h}" rx="{h / 2 if kind == "q" else 12}" fill="{FILL[kind]}"' + (' stroke="#d63d32" stroke-width="2"' if kind == 'step' else '') + '/>')
        top = y + h / 2 - (len(lines) - 1) * 9.5 + 5
        for i, l in enumerate(lines):
            out.append(f'<text x="{x + W / 2}" y="{top + 19 * i}" fill="{"#fff" if kind == "dark" else "#22262e"}"{"" if i else " class=" + chr(34) + "b" + chr(34)}>{escape(l)}</text>')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {wide} {high}" width="{wide}" height="{high}">'
            '<style>text{font:14px "Segoe UI",Inter,Ubuntu,Roboto,Arial,sans-serif;text-anchor:middle}.b{font-weight:700;font-size:15px}.t{font-weight:700;fill:#22262e}.l{fill:none;stroke:#535b67;stroke-width:1.8;marker-end:url(#a)}</style>'
            '<marker id="a" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L10 5L0 10z" fill="#535b67"/></marker>'
            f'<rect width="{wide}" height="{high}" rx="16" fill="#fff"/>' + ''.join(out) + '</svg>\n')


YES, NO = ('oui', 'yes'), ('non', 'no')
SCHEMAS = {
    # From the first theme to the grand final.
    'campaign': ([
        ('start', 1, 0, 'act', ['Avant de commencer', '3 thèmes à défendre,', '3 squelettes à cacher'], ['Before the start', '3 themes to defend,', '3 skeletons to hide']),
        ('weeks', 1, 1, 'act', ['Semaine après semaine', 'de 3 à 8 actions, en secret,', 'tous en même temps'], ['Week after week', '3 to 8 actions, in secret,', 'all at the same time']),
        ('first', 1, 2, 'q', ['Premier tour', 'vers 85 % de la campagne'], ['First round', 'at about 85% of the campaign']),
        ('won', 0, 3, 'good', ['Plus de la moitié des voix', 'élu·e tout de suite'], ['More than half of the votes', 'elected at once']),
        ('in', 1, 3, 'neu', ['Au moins 10 %', 'ou dans les deux premiers :', 'qualifié·e'], ['At least 10%', 'or one of the best two:', 'qualified']),
        ('out', 2, 3, 'bad', ['Moins de 10 %', 'éliminé·e, mais toujours', 'dans la partie'], ['Less than 10%', 'out of the race,', 'but still in the game']),
        ('second', 1, 4, 'q', ['Second tour', 'un quart des électeurs', 'hésite à nouveau'], ['Second round', 'a quarter of the voters', 'hesitate again']),
        ('press', 2, 4, 'neu', ['La presse', 'aidez un finaliste pour', 'devenir son adjoint·e'], ['The press', 'help a finalist to become', 'their deputy']),
        ('mayor', 1, 5, 'good', ['Maire et adjoints', 'ils gagnent ensemble'], ['Mayor and deputies', 'they win together']),
        ('final', 1, 6, 'act', ['Grande finale', 'avec plusieurs villes : le maire,', 'un adjoint, puis les suivants'], ['Grand final', 'with several cities: the mayor,', 'a deputy, then the next places']),
    ], [('start', 'weeks'), ('weeks', 'first'), ('first', 'won'), ('first', 'in'), ('first', 'out'), ('in', 'second'), ('out', 'press'), ('won', 'mayor'), ('second', 'mayor'), ('press', 'mayor'), ('mayor', 'final')]),
    # One week.
    'week': ([
        ('before', 0, 0, 'neu', ['1. Avant la semaine', 'visiteurs, alliances, scandales :', 'une réponse à chacun'], ['1. Before the week', 'visitors, alliances, scandals:', 'one answer each']),
        ('plan', 1, 0, 'act', ['2. Le plan', 'choisissez vos actions', 'en secret'], ['2. The plan', 'choose your actions', 'in secret']),
        ('all', 2, 0, 'q', ['3. Tout arrive d’un coup', 'pour tout le monde', 'en même temps'], ['3. Everything happens', 'for everybody', 'at the same time']),
        ('report', 2, 1, 'neu', ['4. Le bilan', 'qui monte, qui tombe,', 'et pourquoi'], ['4. The report', 'who goes up, who falls,', 'and why']),
        ('after', 1, 1, 'bad', ['Ce qui a éclaté', 'on y répond', 'la semaine suivante'], ['What has come out', 'gets an answer', 'the week after']),
        ('next', 0, 1, 'act', ['Une nouvelle semaine', '+1 action par rival', 'qui vous a attaqué'], ['A new week', '+1 action for each rival', 'who attacked you']),
    ], [('before', 'plan'), ('plan', 'all'), ('all', 'report'), ('report', 'after'), ('after', 'next'), ('next', 'before')]),
    # How a campaign grows.
    'grow': ([
        ('crew', 0, 0, 'act', ['Recruter', '3 militants pour 3$'], ['Recruit', '3 activists for $3']),
        ('walk', 1, 0, 'act', ['Faire campagne', '2$, avec 2 militants', 'ou plus : de l’influence'], ['Campaign', '$2, with 2 activists', 'or more: influence']),
        ('lead', 2, 0, 'good', ['Diriger le quartier', 'le premier en influence'], ['Lead the district', 'first in influence']),
        ('power', 0, 1, 'neu', ['Son pouvoir spécial', 'différent dans', 'chaque quartier'], ['Its special power', 'different in', 'each district']),
        ('gifts', 1, 1, 'neu', ['Ses donateurs', 'de 5 à 15$,', 'toutes les 5 semaines'], ['Its donors', '$5 to $15,', 'every 5 weeks']),
        ('build', 2, 1, 'neu', ['Construire', 'chaque étage : 2$ par semaine,', 'et des donateurs plus riches'], ['Build', 'each floor: $2 a week,', 'and richer donors']),
        ('gain', 1, 2, 'good', ['Des voix et de l’argent', 'chaque semaine,', 'selon votre influence'], ['Votes and money', 'every week,', 'from your influence']),
        ('more', 1, 3, 'act', ['Le quartier voisin', 'l’influence y voyage déjà :', 'recommencez'], ['The next district', 'influence travels there:', 'start again']),
    ], [('crew', 'walk'), ('walk', 'lead'), ('lead', 'power'), ('lead', 'gifts'), ('lead', 'build'), ('power', 'gain'), ('gifts', 'gain'), ('build', 'gain'), ('gain', 'more')]),
    # Bringing a rival down.
    'attack': ([
        ('dig', 0, 0, 'act', ['Fouiller son placard (4$)', 'discret, on trouve', 'toujours quelque chose'], ['Search the closet ($4)', 'discreet, always finds', 'something']),
        ('probe', 1, 0, 'act', ['Enquêter (2$)', 'cherche une magouille :', 'la preuve'], ['Investigate ($2)', 'looks for a bribe:', 'the proof']),
        ('smear', 2, 0, 'act', ['Lancer une rumeur (7$)', 'sans aucune preuve'], ['Spread a rumour ($7)', 'without any proof']),
        ('reveal', 0, 1, 'neu', ['Attendre, puis tout sortir', 'le bon moment : une cible', 'peu crédible'], ['Wait, then bring it out', 'the right moment: a target', 'whom few believe']),
        ('police', 1, 1, 'step', ['La police (4$)', 'avec la preuve'], ['The police ($4)', 'with the proof']),
        ('bet', 2, 1, 'step', ['La police (4$)', 'sur la foi de la rumeur :', 'un pari'], ['The police ($4)', 'on the word of a rumour:', 'a bet']),
        ('scandal', 0, 2, 'good', ['Un scandale', 'ses voix baissent, une part', 'des déçus vient chez vous'], ['A scandal', 'they lose votes, and a part', 'of these come to you']),
        ('judge', 1, 2, 'step', ['Le juge', 'une autre preuve :', 'peine +25 %'], ['The judge', 'one more proof:', 'penalties +25%']),
        ('lie', 2, 2, 'bad', ['Et si c’est faux ?', 'le mensonge peut', 'se retourner contre vous'], ['And if it is false?', 'the lie may turn', 'against you']),
        ('worse', 0, 3, 'dark', ['Pour alourdir la note', 'attiser le scandale (2$),', 'soudoyer police ou juge (30$)'], ['To make it worse', 'fan the flames ($2), bribe', 'the police or the judge ($30)']),
        ('trial', 1, 3, 'good', ['Le procès', 'moins de voix, une amende,', 'parfois la prison'], ['The trial', 'fewer votes, a fine,', 'sometimes jail']),
    ], [('dig', 'reveal'), ('probe', 'police'), ('smear', 'bet'), ('reveal', 'scandal'), ('police', 'judge'), ('bet', 'lie'), ('judge', 'trial'), ('worse', 'trial')]),
    # A true case against you.
    'case': ([
        ('found', 1, 0, 'act', ['Une magouille est trouvée', 'enquête, contrôle fiscal,', 'soupçons à 100'], ['A bribe is found', 'investigation, tax audit,', 'suspicion at 100']),
        ('press', 1, 1, 'step', ['La presse'], ['The press']),
        ('police', 1, 2, 'step', ['La police', 'tout de suite, si un rival l’envoie', 'ou si elle a fouillé chez vous'], ['The police', 'at once, if a rival sent them', 'or if they searched your closet']),
        ('judge', 1, 3, 'step', ['Le juge'], ['The judge']),
        ('trial', 1, 4, 'bad', ['Le procès', 'des voix en moins,', 'et une amende'], ['The trial', 'fewer votes,', 'and a fine']),
        ('jail', 1, 5, 'dark', ['La prison', 'avec 6 magouilles, ou à la', 'deuxième condamnation'], ['Jail', 'with 6 bribes, or the', 'second time found guilty']),
        ('hush', 0, 1, 'neu', ['Payer le silence', 'au moins deux fois, une', 'fois par semaine.', '', 'Quelqu’un peut parler :', '30 % de risque à chaque fois.', '', 'Et ce silence laisse', 'de nouvelles magouilles.'], ['Buy silence', 'at least twice, once', 'a week.', '', 'Somebody may talk:', '30% risk each time.', '', 'And this silence leaves', 'new bribes behind.'], 3),
        ('sorry', 2, 1, 'good', ['Tout avouer', 'l’affaire est close.', '', 'À la presse, cela coûte', 'moins qu’un procès.', '', 'Le plus tôt', 'est le moins cher.'], ['Confess', 'the case is closed.', '', 'With the press, it costs', 'less than a trial.', '', 'The sooner,', 'the cheaper.'], 3),
    ], [('found', 'press'), ('press', 'police'), ('police', 'judge'), ('judge', 'trial'), ('trial', 'jail'), ('press', 'hush'), ('press', 'sorry'), ('police', 'hush'), ('police', 'sorry'), ('judge', 'hush'), ('judge', 'sorry')]),
    # A false story about you.
    'rumour': ([
        ('lie', 1, 0, 'act', ['Une fausse histoire', 'court sur vous'], ['A false story', 'about you is going round']),
        ('sue', 0, 1, 'neu', ['Porter plainte (3$)', 'l’auteur est démasqué : −3 voix,', 'et +2 pour vous'], ['File a complaint ($3)', 'the author is named: −3 votes,', 'and +2 for you']),
        ('deny', 2, 1, 'bad', ['Tout nier, ou se taire', '6 semaines de voix perdues : 1,', 'plus 1 par tranche de 200 voix'], ['Deny, or say nothing', '6 weeks of votes lost: 1, and', '1 more for every 200 votes']),
        ('search', 0, 2, 'q', ['La police fouille chez vous', '15 % de risque par squelette', 'ou magouille, 60 % au plus'], ['The police search your closet', '15% risk for each skeleton', 'or bribe, 60% at most']),
        ('later', 2, 2, 'neu', ['La rumeur reste', 'un rival peut vous envoyer', 'la police sans preuve'], ['The rumour stays', 'a rival can send you the', 'police without a proof']),
        ('fine', 0, 3, 'good', ['Rien trouvé', 'c’est fini : une seule', 'voix perdue'], ['Nothing found', 'it is over: only', 'one vote lost']),
        ('bone', 1, 3, 'bad', ['Un squelette', 'scandale la semaine suivante :', 'silence, excuses, déni…'], ['A skeleton', 'a scandal next week:', 'silence, apology, denial…']),
        ('bribe', 2, 3, 'bad', ['Une magouille', 'une vraie affaire, tout de suite', 'à l’étape police'], ['A bribe', 'a true case, at once', 'with the police']),
        ('author', 1, 4, 'dark', ['L’auteur de la rumeur', 'gagne une part', 'des voix que vous perdez'], ['The author of the rumour', 'wins a part of the votes', 'that you lose']),
    ], [('lie', 'sue'), ('lie', 'deny'), ('sue', 'search'), ('deny', 'later'), ('search', 'fine'), ('search', 'bone'), ('search', 'bribe'), ('bone', 'author'), ('bribe', 'author')]),
    # From a rumour to an innocent in jail.
    'sham': ([
        ('smear', 0, 0, 'act', ['Une rumeur', 'ou un faux scandale :', 'une piste de 6 semaines'], ['A rumour', 'or a fake scandal:', 'a lead for 6 weeks']),
        ('police', 1, 0, 'act', ['Un rival envoie la police', 'sans preuve ; il dirige', 'un quartier Services'], ['A rival sends the police', 'without a proof; they lead', 'a Services district']),
        ('hides', 1, 1, 'q', ['La cible cache-t-elle', 'une magouille ?'], ['Is the target hiding', 'a bribe?']),
        ('real', 2, 1, 'neu', ['Une vraie affaire', 'dès l’étape police'], ['A true case', 'with the police at once']),
        ('sees', 1, 2, 'q', ['La police voit le mensonge ?', 'chance : la moitié de', 'la crédibilité de la cible'], ['Do the police see the lie?', 'chance: half of the', 'credibility of the target']),
        ('fine', 2, 2, 'good', ['Une amende en voix', '3 % pour la rumeur,', '2 % pour la police'], ['A fine in votes', '3% for the rumour,', '2% for the police']),
        ('push', 1, 3, 'q', ['Quelqu’un va-t-il', 'chez le juge ?'], ['Does somebody go', 'to the judge?']),
        ('closed', 2, 3, 'neu', ['Affaire classée', 'après 2 semaines'], ['Case closed', 'after 2 weeks']),
        ('judge', 1, 4, 'q', ['Le juge voit le mensonge ?', 'chance : la crédibilité', 'entière'], ['Does the judge see the lie?', 'chance: all of', 'the credibility']),
        ('court', 2, 4, 'good', ['Les accusateurs jugés', 'une accusation', 'pour chaque rôle'], ['The accusers on trial', 'one charge for', 'each part they played']),
        ('jail', 1, 5, 'bad', ['Erreur judiciaire', 'un innocent en prison', 'de 3 à 6 semaines'], ['Miscarriage of justice', 'an innocent in jail', 'for 3 to 6 weeks']),
        ('truth', 2, 5, 'good', ['La vérité éclate', '100 % de crédibilité, ses voix', 'rendues, et une revanche'], ['The truth comes out', '100% credibility, votes given', 'back, and a score to settle']),
        ('help', 0, 2, 'good', ['Pour la vérité, chaque fois', 'jouer franc jeu : +25', 'porter plainte : +15'], ['For the truth, each time', 'coming clean: +25', 'a complaint: +15']),
        ('hide', 0, 4, 'dark', ['Contre elle, chaque fois', 'pot-de-vin : −40', 'fausses preuves : −20'], ['Against it, each time', 'a bribe: −40', 'false evidence: −20']),
    ], [('smear', 'police'), ('police', 'hides'), ('hides', 'real', *YES), ('hides', 'sees', *NO), ('sees', 'fine', *YES), ('sees', 'push', *NO), ('push', 'closed', *NO), ('push', 'judge', *YES), ('judge', 'court', *YES), ('judge', 'jail', *NO), ('jail', 'truth'), ('help', 'sees'), ('hide', 'judge')]),
}

if __name__ == '__main__':
    for name, (boxes, arrows) in SCHEMAS.items():
        for lang, code in enumerate(['fr', 'en']):
            (Path(__file__).parent / 'img' / f'{name}.{code}.svg').write_text(draw(boxes, arrows, lang), encoding='utf-8')
