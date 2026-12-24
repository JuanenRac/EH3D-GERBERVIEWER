# EH3D-GERBERVIEWER: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| The window painting a layer with its opacity as a whole | The stack of layers and its software picture paint a layer as a whole, but the window paints each shape on its own, so the opacity adds up where they overlap | the drawing of the window groups the shapes of a layer before it paints them |
| An image scale that differs between the axes (`SF`) on tracks and arcs | It is said as not drawn exactly: a stretched pen or arc is not round | a real file needs it |
| The exact gap between every kind of shape in `measure` | The command `gap` does it between two layers, but `measure` keeps the numbers it gave so that its output does not change | a change in the output of `measure` is accepted |
| Real boards | No collection of real files has been used; the tests read the public example files | a person gives boards to compare with |
| Writing a layer | The program is a viewer; writing a file for a maker would need the format checked against the maker | a person asks for a file to be written |
| Comparing two versions of a layer (what was added and what was removed) | The program checks layers against each other but does not draw the difference between two revisions of one file | the shapes of a layer can be combined with the booleans of the shared geometry |
| Choosing by hand the function of a layer | The colour and the name come from the attribute `.FileFunction`, or from the extension of the file when there is none, and no manual choice exists | the window has a place to choose it |
