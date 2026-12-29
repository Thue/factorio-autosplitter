#!/usr/bin/env python3
"""make_splits.py <part> <folder> [<auto splitter> <the folder as the auto splitter sees it>]: writes splits.lss, and splits.txt next to it, for a part of the tests.
With an auto splitter, it is written into splits.lss, for LiveSplit One. Prints the number of segments."""
import sys
from xml.sax.saxutils import escape
# the lines of the text file are in another order than the segments, on purpose
PARTS = {
 'splits': (['Automation', 'By hand', 'Popup [achievement: as-test-popup]', '-The alert', '{Group}Won & done'],
            '# a comment\nwon & done = Victory\n\nThe alert = alert:Splitme now\nautomation = tech: automation\n'),
 'blueprint': (['Mall [blueprint: Mall]', 'B', 'C', 'D'], 'D = blueprint: In a book\nC = blueprint: Saved\nB = blueprint: Second\n'),
 'order': (['Forgotten', 'Mall [blueprint: Mall]', 'Automation [tech: automation]', 'Logistics [tech: logistics]', 'By hand', 'Mall again [blueprint: Mall]', 'Walls [tech: stone-wall]', 'Military [tech: military]', 'Forgotten too', 'Won [victory]'], ''),
 'rocket': (['Win [victory]'], ''),
 'refuse': (['Win [victory]'], ''),
 'timer': (['Automation', 'By hand', 'Victory'], 'Victory = victory\nAutomation = tech: automation\n'),
 'fields': (['Automation', 'By hand', 'Victory'], 'Victory = tech: logistics\n')}   # the fields say something else: see timer.sh
FIELDS = {'Automation': 'tech: automation', 'Victory': 'victory'}
part, folder = sys.argv[1:3]; names, lines = PARTS[part]; auto = ''
if len(sys.argv) > 3:
    own = ''.join(f'<Setting id="trigger of {k}" type="string" value="{v}" />' for k, v in FIELDS.items()) if part == 'fields' else ''
    auto = f'<Version>1.0</Version><ScriptPath>{sys.argv[3]}</ScriptPath><CustomSettings><Setting id="splits" type="string" value="{sys.argv[4]}/splits.lss" />{own}</CustomSettings>'
open(folder + '/splits.txt', 'w', newline='').write(lines.replace('\n', '\r\n'))
open(folder + '/splits.lss', 'w').write('<?xml version="1.0" encoding="UTF-8"?><Run version="1.7.0"><GameIcon /><GameName>Factorio</GameName><CategoryName>Test</CategoryName><Metadata><Run id="" /><Platform usesEmulator="False"></Platform><Region></Region><Variables /></Metadata><Offset>00:00:00</Offset><AttemptCount>0</AttemptCount><AttemptHistory /><Segments>'
    + ''.join(f'<Segment><Name>{escape(n)}</Name><Icon /><SplitTimes><SplitTime name="Personal Best" /></SplitTimes><BestSegmentTime /><SegmentHistory /></Segment>' for n in names)
    + f'</Segments><AutoSplitterSettings>{auto}</AutoSplitterSettings></Run>')
print(len(names))
