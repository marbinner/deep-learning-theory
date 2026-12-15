---
type: definition
kind: procedure
family: positional-encoding
summary: "Positional skip-wise training (PoSE) splits a training sequence into chunks whose position IDs start at random offsets within the longest test length, so training covers the position IDs and relative distances a longer test sequence uses."
axis: architecture
source: "[[golowich2025role]]"
locator: "Section 2.2"
scheme: rotary
learned: no
applied-to: input
about: ["[[Positional encoding]]", "[[Length generalization]]"]
review: draft
---

A model with the [[RoPE|rotary position embedding]] is trained on sequences of at most $n_{\mathrm{train}}$ tokens but evaluated on sequences up to a longer length $n_{\mathrm{max}}$. **Positional skip-wise training** (PoSE) trains it as follows: fix a number of chunks $c$; a training sequence of $\ell$ tokens is split into $c$ contiguous chunks, and the chunks are assigned random contiguous runs of position IDs inside $[1, n_{\mathrm{max}}]$, the first position ID of each chunk greater than the last position ID of the previous chunk; the model is trained on the next-token prediction objective with these position IDs. At test time the model uses the true position IDs $(1, 2, \ldots, L)$ of a sequence of length $L$. With $c = 2$, as in the source's experiments, a sequence is split at a uniformly random position and the two chunks receive position IDs starting at $\min\{J_0, J_1\}$ and $\max\{J_0, J_1\} + \ell_{\mathrm{first}}$ for $J_0, J_1$ drawn uniformly from $[n_{\mathrm{max}} - \ell]$.

The technique aims at two properties of the position IDs the model sees: (a) the position IDs used during training cover all position IDs $1, \ldots, n_{\mathrm{max}}$ that a test-time sequence could use, and (b) the differences between position IDs seen in training are of similar magnitude to those seen at test time. It adds no parameter and changes the architecture in no way; only the position IDs of the training sequences differ from the true ones.

> [!notation]
> - $n_{\mathrm{train}}$ — the longest sequence a model is trained on with PoSE, in tokens; the chunks' position IDs can reach beyond it.
> - $n_{\mathrm{max}}$ — the longest sequence the model is evaluated on, in tokens; the source writes this quantity as `L_max`.
> - $c$ — the number of chunks a training sequence is split into; the source's experiments take $c = 2$.
> - $J_0$, $J_1$ — the two random starting offsets of the chunks' position IDs, drawn uniformly from $[n_{\mathrm{max}} - \ell]$ for a training sequence of $\ell$ tokens.
> - $\ell_{\mathrm{first}}$ — the length of the first chunk of a training sequence; the source writes this quantity as `\ell_1`.

```quote
The Positional skip-wise (PoSE) technique Zhu et al. (2023) (see also Wu et al. (2024)) aims to ensure that: (a) the position IDs used during training cover all posible position IDs $1,\ldots,L_{\mathsf{max}}$ that could be observed at test-time (where $L_{\mathsf{max}}$ is the maximum length of a test-time sequence), and (b) the differences between different position IDs seen in training sequences is of similar magnitude to that seen in testing sequences. To do so, we fix an integer $c$ denoting a number of chunks, and given a sequence of tokens $\mathbf{X}=(\mathbf{X}_{1},\ldots,\mathbf{X}_{\ell})$ during training, we partition $\mathbf{X}$ into $c$ contiguous chunks (i.e., subsequences) and assign to each chunk a random contiguous sequence of position IDs so that the first position ID of each chunk is greater than the last position ID of the previous chunk. At test time, one simply uses the true position IDs, namely $(1,2,\ldots,L)$, corresponding to a sequence $\mathbf{X}$ of length $L$.
```

## Remarks

- The source describes the technique in the form it uses for its experiments and credits the method to Zhu et al. (2023), with a variant of Wu et al. (2024); this note is written from the source's description, not from the method paper itself.
- The chunks' position IDs are contiguous runs but not contiguous in general: two chunks can start at IDs far apart, so a training sequence exhibits relative distances that no single true sequence of length $n_{\mathrm{train}}$ contains, which is the property (b) above.
- [[Length generalization (definition)|Length generalization]] of a model trained with PoSE is the property measured in [[Length generalization holds while the task's sparsity stays at the training sparsity]]; the technique itself says nothing about which tasks it helps.
- At test time the position IDs are the true ones, so unlike [[Position interpolation]] the method changes nothing at inference; the source notes that training from scratch with PoSE alone did not yield good performance at the longer length on its language-modelling task, and trained without PoSE for roughly 70% of the iterations before switching (Section 5.3).