---
type: result
summary: "The joint distribution of the scrubbed inputs to every node of the treeified interpretation equals the product distribution of the consistent inputs."
rigor: proved
kind: theorem
provenance: published
source: "[[Chan et al. 2022]]"
locator: "Appendix, Lemma 1"
about: "[[Causal scrubbing]]"
assumes: []
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
shows: []
uses: ["[[Scrubbed expectation]]"]
models: []
architectures: []
review: draft
---

Let $D$ be the input distribution for a behaviour $f$ on a domain $\mathcal{X}$, and let $\mathcal{I}_T$ be the treeified interpretation of a [[Causal scrubbing hypothesis]]. Run the [[Resampling ablation|scrubbing]] algorithm on $\mathcal{I}_T$ with input distribution $D$: it assigns a datum of $\mathcal{X}$ to every node of $\mathcal{I}_T$, starting from the root and moving up, sampling for each node a datum from $D$ subject to agreeing with the datum of its parent on that node of $\mathcal{I}_T$. Then for every node of $\mathcal{I}_T$ the joint distribution of the scrubbed inputs to that node equals the product distribution of the $f$-consistent inputs to that node. The proof is by induction on the tree: the key observation is that the datum of every node is distributed according to $D$, because sampling from $D$ subject to an equivalence class defined by a quantity that is itself distributed according to $D$ gives a datum distributed according to $D$ within that class, and the classes partition $\mathcal{X}$ (the source's proof states the induction and the equivalence classes but not the partition; the partition is the wiki's gloss).

> [!notation]
> - $D$ — the dataset: the inputs whose behaviour $f$ is measured on, with their labels; the dataset the resampling ablation's replacement is sampled from.
> - $T$ — the tree: the interpretation $\mathcal{I}$ rewritten as a tree so that separate inputs can be given to different parts of the model; $\mathcal{I}_T$ is the treeified interpretation.

```quote
**Lemma 1:** For every node $u \in I_T$, the joint distribution of scrubbed inputs to $u$ is equal to the product distribution of $f$-consistent inputs to $u$.

**Proof:** Recall that the causal scrubbing algorithm assigns a datum in $X$ to every node of $\mathcal{I}_T$, starting from the root and moving up. The key observation is that for every node $u$ of $\mathcal{I}_T$, the distribution of the datum of $u$ is exactly $D$. We can see this by induction. Clearly this is true for the root. [...] Since (by assumption) the datum of $v$ is distributed according to $D$, so is the datum of $u$.
```

## Proof

The appendix post proves Lemma 1 by induction on the tree $\mathcal{I}_T$: the root's datum is drawn from $D$, and if the parent's datum is distributed according to $D$, then the child's datum, drawn from $D$ subject to the equivalence class the parent defines, is also distributed according to $D$. The source's proof states the induction and the equivalence classes; that the classes partition $\mathcal{X}$ is the wiki's gloss.

## Remarks

- The appendix post proves a companion result, Theorem 2: the joint distribution of the top-level scrubbed inputs is the maximum-entropy distribution on $\mathcal{X}^n$ subject to the constraint of Lemma 1. Together they say that the scrubbing algorithm samples the most random inputs that still respect the equivalences the hypothesis declares.
- The result is about the distribution of the inputs the algorithm assigns, not about the behaviour of the model: it holds for every hypothesis and every model, and says nothing about whether the hypothesis is accurate.
- The source writes the domain `X` and the interpretation $\mathcal{I}_T$; this note uses the wiki's $\mathcal{X}$ for the domain and keeps $\mathcal{I}_T$ for the treeified interpretation, as the source does.