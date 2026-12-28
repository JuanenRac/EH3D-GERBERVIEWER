# EH3D-GERBERVIEWER: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| An image scale that differs between the axes (`SF`) on tracks and arcs | It is said as not drawn exactly: a stretched pen or arc is not round | a real file needs it |
| The exact gap between every kind of shape in `measure` | The command `gap` does it between two layers, but `measure` keeps the numbers it gave so that its output does not change | a change in the output of `measure` is accepted |
| Real boards | No collection of real files has been used; the tests read the public example files | a person gives boards to compare with |
| Writing a layer | The program is a viewer; writing a file for a maker would need the format checked against the maker | a person asks for a file to be written |
| Keeping the function chosen by hand | The choice lasts while the window is open; a place to keep it (the settings or the project) is not decided | a person has to choose the same function again and again |
| Comparing two whole jobs at once | The comparison is of one layer with one file; pairing the files of two revisions of a board needs a rule for their names | real revisions of a board are given to try it with |
