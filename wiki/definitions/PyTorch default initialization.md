---
type: definition
kind: procedure
summary: The initialization that the library PyTorch applies to the layers of a network when the code that builds it names none.
axis: initialization
source: "[[nakkiran2021deep]]"
locator: "Appendix B.2"
review: draft
---

The **PyTorch default initialization** is the initialization that the software library PyTorch applies to each layer of a network when the code that builds the network names none. Experiments report it by this name.

```quote
Initialization: We use the default initialization provided by PyTorch for all the layers.
```

## Remarks

The source names the initialization and does not write out its distributions, and neither does this note: they are in the documentation of the library, which was not opened for it. Until they are written out, the note says only that two experiments which name it started in the same way.
