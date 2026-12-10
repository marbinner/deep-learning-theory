---
type: result
summary: "The critical learning capacity of a large tree-like committee machine, whose K hidden units read disjoint blocks of independent inputs, is (16/π)√(ln K), from a replica analysis of the volumes of the internal representations."
rigor: heuristic
provenance: published
source: "[[monasson1996learning]]"
locator: "Sections III and IV, Equations (18) and (23)"
assumes: ["[[Non-overlapping committee machine on binary patterns]]"]
independent-of: [initialization, objective, algorithm]
models: []
review: draft
---

The source studies a [[Committee machine (definition)|committee machine]] of a tree-like kind: $K$ non-overlapping perceptrons, hidden unit $\ell$ reading its own block of $N/K$ input coordinates, the output the sign of the sum of the $K$ hidden votes, trained on $P = \alpha N$ binary unbiased random patterns. The **critical learning capacity** — the largest training set the network can store, defined by the Gardner volume of consistent weight vectors going to zero — is the value the source expects to equal the two critical numbers it computes:

$$\alpha_{\mathrm{c}} = \frac{16}{\pi} \sqrt{\log K}$$

in the limit of large $K$. The source computes this by a replica analysis of the distribution of volumes associated to the internal representations of the training examples: the entropy of the total number of implementable internal representations and the entropy of the dominant ones each vanish at a critical value, $(16/\pi)\sqrt{\log K}$ in equations (18) and (23); for large $K$ the two values coincide, and the source reasonably expects the critical capacity to equal them and to scale as $(16/\pi)\sqrt{\log K}$. Both entropies have the same large-$K$ expansion $\log K - \pi^2 \alpha^2 / 256 + O(\log \alpha)$.

```quote
The study of the distribution of volumes associated to the internal representations of learning examples allows us to derive the critical learning capacity ($\alpha_{c}=\frac{16}{\pi}\sqrt{\ln K}$) of large committee machines, to verify the stability of the solution in the limit of a large number $K$ of hidden units and to find a Bayesian generalization cross–over at $\alpha=K$. [...] For large $K$, $\alpha_{D}$ coincide with $\alpha_{R}$. Reasonnably, we expect $\alpha_{c}$ to be equal to these critical numbers and to scale as $\frac{16}{\pi}\sqrt{\ln(K)}$ too.
```

> [!notation]
> - $\alpha_{\mathrm{c}}$ — the critical learning capacity: the value of the load at which the network can no longer store the training patterns without error.

## Derivation

The source partitions the weight space into volumes, one for each internal representation of the training patterns, and computes the entropies of the distributions of these volumes in the large-$K$ limit by a replica-symmetric calculation (Sections III and IV). The entropies are obtained from the saddle-point equations of the replica free energy by Legendre transforms. The entropy of all implementable internal representations, equation (17), has the expansion $\log K - \pi^2\alpha^2/256 + O(\log\alpha)$ and vanishes at $\alpha_{\mathrm{R}} = (16/\pi)\sqrt{\log K}$, equation (18); the entropy of the dominant ones, equation (22), has the same expansion and vanishes at $\alpha_{\mathrm{D}} = (16/\pi)\sqrt{\log K}$, equation (23). The two critical values coincide for large $K$, and the source writes that it "reasonably expect[s]" the critical capacity $\alpha_{\mathrm{c}}$ to equal these critical numbers and to scale as $(16/\pi)\sqrt{\log K}$: the identification of $\alpha_{\mathrm{c}}$ with the vanishing points is the source's expectation, not a derived equality.

## Remarks

- The calculation is a replica analysis, not a proof. The source checks the stability of the replica-symmetric solution by looking at the two most dangerous replicon modes (Section V), but a complete stability analysis would require the full spectrum of the Hessian.
- The setting is the storage problem: the training patterns are binary unbiased random patterns, not the labels of a teacher network, and the capacity is the largest set of patterns the network can store with a consistent weight vector. The source treats generalization, with a teacher that generates a learnable rule, only in Section VI; the cross-over it finds there is at $\alpha = K$, above this capacity: above it a single domain of weight space survives and the generalization error asymptotically decreases as a constant divided by $\alpha$. The source does not discuss any transition concerning the symmetry among hidden units; that is a different phenomenon, treated in [[Committee machine specialization transition]] for the fully connected committee machine.
- The architecture is the tree-like committee machine of the source — each hidden unit reads its own block of the input — and not the fully connected one of [[aubin2019committee]]; see [[Non-overlapping committee machine on binary patterns]] for the setting this result holds under.