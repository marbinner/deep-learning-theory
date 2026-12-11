---
type: definition
kind: procedure
summary: "A RASP program compiles to a transformer by tracing its computation flow: each aggregation becomes an attention head after its inputs, and each elementwise operation a feed-forward operation at the earliest layer that holds its inputs."
source: "[[weiss2021thinking]]"
locator: "Section 3.1"
review: draft
---

The **compilation of a RASP program to a transformer** is the procedure that reads a transformer architecture off the program's computation graph. Every aggregation becomes one attention head, placed at a layer later than every aggregation its selector and its values depend on; every elementwise operation becomes a feed-forward operation, placed at the earliest layer that contains all of its inputs. Two aggregations at the same layer with the same selector can share one head, and a selector reused in several aggregations is a separate head for each use. The number of layers the program needs is the length of the longest chain of dependent aggregations, and the number of heads in a layer is the number of aggregations placed there. The procedure fixes an upper bound on the layers and heads of a transformer that computes the program, not the weights of that transformer.

> [!notation]
> - $h$ — the number of attention heads in one layer of the transformer that a RASP program compiles to.

```quote
Converting an s-op to a transformer architecture is as simple as tracing its computation flow out from the base s-ops. Each aggregation is an attention head, which must be placed at a layer later than all of its inputs. Elementwise operations are feedforward operations, and sit in the earliest layer containing all of their dependencies. Some optimisations are possible: for example, aggregations performed at the same layer with the same selector can be merged into the same attention head. A “full" compilation—to concrete transformer weights—requires to e.g. derive MLP weights for the elementwise operations, and is beyond the scope of this work.
```

## Remarks

- The paper calls the result of the procedure an upper bound: a program that compiles to a given number of layers and heads shows that a transformer of that size can compute the task, not that no smaller one can (Section 5).
- The translation of a selector to an attention pattern uses uniform weights over the selected positions and strongly negative scores elsewhere, which the paper says is supported by attention patterns found in earlier work (Section 3.1).
- A selector that is reused may need a head for each aggregation that uses it, because an attention head produces one output at a time; this is why `selector_width` costs one or two selectors, depending on whether a beginning-of-sequence token can be assumed (Section 3.1, Appendix B.1).
