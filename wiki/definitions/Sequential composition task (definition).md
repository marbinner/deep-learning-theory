---
type: definition
kind: object
summary: A task whose inputs are sequences of module tokens denoting compositions of atomic functions and whose labels are the composed outputs.
axis: [data, target]
source: "[[pruthi2026evaluating]]"
locator: "Section 3, Definition 3.1"
review: draft
---

A **sequential composition task** is a task over a finite set of module functions, each mapping sequences over a vocabulary of fixed length to sequences of the same length. A composition is an ordered tuple of module functions applied to an input sequence, with intermediate outputs after each module. The model reads a token sequence naming the modules and the input and is trained autoregressively to predict the final output; in task-based compositional generalization the supports of the train and test distributions over module sequences are disjoint (Definition 3.1 of the source). The definition fixes both the data and the target.

```quote
Consider a set of $n$ module functions $\mathcal{F}=\{f_{1},\ldots,f_{n}\}$, where each $f_{i}:\mathcal{V}^{m}\rightarrow\mathcal{V}^{m}$ maps input sequences to output sequences over vocabulary $\mathcal{V}$. A sequential composition of length $k$ is an ordered sequence $(f_{1},\ldots,f_{k})$ applied as $\mathbf{y}=(f_{k}\circ\cdots\circ f_{1})(\mathbf{x})$, with intermediate outputs $\mathbf{y}_{j}=(f_{j}\circ\cdots\circ f_{1})(\mathbf{x})$. Compositions are represented using module tokens $\mathcal{T}=\{t_{1},\ldots,t_{n}\}$, with input sequence $(t_{1},\ldots,t_{k},x_{1},\ldots,x_{m})$; models are trained auto-regressively to predict the output. Data tokens are sampled uniformly from $\mathcal{V}^{m}$ in both train and test distributions.
```

## Remarks

- The source also defines composition equivalence: two compositions are equivalent over an input subspace when they agree on every input in that subspace ([[Composition equivalence (definition)]]).
- The paper evaluates within-length splits and cross-length splits, with identity modules used as padding to align sequence lengths in the cross-length setting; the definition above does not fix the choice of split.
