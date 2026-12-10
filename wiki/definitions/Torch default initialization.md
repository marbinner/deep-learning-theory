---
type: definition
kind: procedure
axis: initialization
summary: The weight initialization that the Torch library applies to the layers of a network when the code that builds it names none.
source: "[[lakshminarayanan2017simple]]"
locator: "Section 3.1"
review: draft
---

The **Torch default initialization** is the weight initialization that the software library Torch applies to the layers of a network when the code that builds the network names none. The source of this note reports it by this name and does not write out the distributions it uses.

```quote
Unless otherwise specified, we used batch size of 100 and Adam optimizer with fixed learning rate of 0.1 in our experiments. [...] We used the default weight initialization in Torch.
```

## Remarks

- The source names the initialization and does not write out its distributions; this note does not either, and the documentation of the library was not opened for it. Until they are written out, the note says only that two experiments which name it started in the same way.
- The library here is Torch, not PyTorch. [[PyTorch default initialization]] is the corresponding definition for the other library, and the two are not the same initialization.
- The source applies the same initialization to each of the networks of its ensembles, and they differ in the random draw.