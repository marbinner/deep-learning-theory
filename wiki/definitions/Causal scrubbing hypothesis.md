---
type: definition
kind: object
summary: "The formal object causal scrubbing tests: a computational graph equal to the behaviour being explained, a human-interpretable graph, and an injective graph homomorphism from the nodes of one to the other."
source: "[[Chan et al. 2022]]"
locator: "Section 2, Setup"
review: draft
---

A **causal scrubbing hypothesis** for a behaviour $f$ on a dataset $D$ over a domain $\mathcal{X}$ is a tuple $h = (G, \mathcal{I}, c)$ of three things. $G$ is a computational graph that implements $f$ and is extensionally equal to it, equal on all of $\mathcal{X}$. $\mathcal{I}$ is a second computational graph, the interpretation: the human-understandable computation that the hypothesis claims the model performs. $c$ is a correspondence from the nodes of $\mathcal{I}$ to the nodes of $G$, required to be an injective graph homomorphism: an edge of $\mathcal{I}$ between two nodes maps to an edge of $G$ between their images. Both graphs have a single input and output node, $c$ maps input to input and output to output, and every input node is of type $\mathcal{X}$, so that both graphs can be evaluated on every input. The nodes of $G$ that $c$ maps to are the **important nodes** of $G$; every other node is claimed unimportant for the behaviour under investigation.

```quote
We then propose a hypothesis about how this behavior is implemented. Formally, a *hypothesis* $h = (G, I, c)$ for $f$ is a tuple of three things: [...] A computational graph $G$, which implements the function $f$ [...] We require $G$ to be *extensionally equal* to $f$ (equal on *all* of $X$) [...] A computational graph $I$, intuitively an 'interpretation' of the model. [...] A correspondence function $c$ from the nodes of $I$ to the nodes of $G$. [...] We require $c$ to be an injective graph homomorphism: that is, if there is an edge $(u,v)$ in $I$ then the edge $(c(u), c(v))$ must exist in $G$.
```

> [!notation]
> - $D$ — the dataset: the inputs whose behaviour $f$ is measured on, with their labels; the dataset the resampling ablation's replacement is sampled from.
> - $G$ — the computational graph that implements the behaviour: the model's computation, rewritten if need be into a more convenient form.
> - $c$ — the correspondence from the nodes of $\mathcal{I}$ to the nodes of $G$, an injective graph homomorphism.
> - $h$ — a hypothesis: the tuple $(G, \mathcal{I}, c)$.
> - $\mathcal{I}$ — the interpretation: the human-understandable computational graph that the hypothesis claims the model implements. The source writes it `I`, which the wiki reserves for the identity matrix.

## Remarks

- The source writes the behaviour $f$ as a function on the domain `X` and the dataset as `D`; this note uses the wiki's $\mathcal{X}$ for the domain and keeps $D$ for the dataset, and writes the interpretation $\mathcal{I}$ where the source writes `I`.
- The correspondence says which nodes correspond, not how to read a value of $\mathcal{I}$ as an activation: "the mapping $c$ doesn't tell you how to translate a value of $I$ into an activation, only which nodes correspond" (Section 2). The algorithm tests a weaker claim than that node values agree: that the equivalence classes on inputs to a node of $\mathcal{I}$ are the same as those on the corresponding node of $G$, which the post says is enough to meaningfully test the hypotheses it is interested in "although it is not strong enough to eliminate all incorrect hypotheses".
- $\mathcal{I}$ may be imperfect: it "is possible that the heuristic is imperfect and will sometimes disagree with the label $y$", in which case the hypothesis claims the model should be incorrect on those inputs.
- [[geiger2025causal]] recasts the hypothesis in its Section 3.5.3 as a high-level causal model with input and output spaces identical to the model's and a surjective partial function from the model's variables to the high-level ones, whose pullback is the minimal circuit; the two formulations play the same role, and this note keeps the source's own tuple.
- The name avoids the wiki's other "scrubbing": [[Concept scrubbing]] is least-squares concept erasure from every layer of a network and has nothing to do with this object.