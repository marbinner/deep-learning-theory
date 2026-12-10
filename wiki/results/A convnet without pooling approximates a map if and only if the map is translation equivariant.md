---
type: result
kind: theorem
summary: A convnet without pooling approximates a map of signals exactly when the map is translation equivariant and continuous in the norm topology.
rigor: proved
provenance: published
source: "[[yarotsky2022universal]]"
locator: "Theorem 3.1"
assumes: ["[[Signal on a grid and its translation]]", "[[Translation-equivariant target]]"]
independent-of: [initialization, objective, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $\Xi$ be a signal on $\mathbb{R}^\nu$ with $c_{\mathrm{in}}$ channels, in the sense of [[Signal on a grid and its translation]], and let $\mathrm{target}$ be a map from such signals to signals with $c_{\mathrm{out}}$ channels that is continuous in the norm topology of $\mathrm{L}^2$. Then $\mathrm{target}$ is a limit point of [[Convolutional network (definition)|basic convnets]] — convnets without pooling, whose layers read a fixed finite window — if and only if $\mathrm{target}$ is translation equivariant, in the sense of [[Translation-equivariant target]].

```quote
A map $f:V\to U$ is a limit point of basic convnets if and only if $f$ is $\mathbb{R}^{\nu}$–equivariant and continuous in the norm topology.
```

> [!notation]
> - $c_{\mathrm{in}}$ — the number of channels of the input signal of a convnet: the $c$ of [[Convolutional network (definition)]] at its first layer.
> - $c_{\mathrm{out}}$ — the number of channels of its output signal.
> - $\mathrm{L}^2$ — the space of square-integrable signals of [[Signal on a grid and its translation]], with its norm topology.
> - $\varepsilon$ — the accuracy that the approximating convnet reaches on a compact set of signals.
> - $a$ — the spacing of the grid on which the convnet's layers act; the limit takes it to zero.
> - $\mathrm{range}$ — the spatial range of the signal that the convnet sees; the limit lets it grow without bound.

## Proof

In the source, Section 3.2. Necessity: a limit point of continuous maps is continuous, and the equivariance passes to the limit because the translation is a bounded linear operator that converges strongly on the discretized grid. Sufficiency: the source builds, on a compact set of signals, an approximate copy operation out of local convolutions (Lemma 3.1), and uses it to give every position the value that the target has at that position, which is what the equivariance of the target asks for.

## Remarks

- "Limit point" is the source's Definition 3.2: for every receptive field, every compact set of signals and every $\varepsilon>0$ there is a convnet with grid spacing at most $a_0$ and spatial range at least $\mathrm{range}_0$ that is within $\varepsilon$ of the target uniformly on that compact set. It is a statement about the continuum limit $a\to 0$, $\mathrm{range}\to\infty$ with the receptive field fixed, not about one finite network trained on a finite sample.
- The construction of the source assembles the approximator from copies of one finite-range convnet translated over the finitely many grid translations that fit the cutoff: Eq. (3.28) of the source sums that convnet over the grid translations up to the cutoff, and it is not an integral over the unbounded translation group. The paper says that a finite convnet on a bounded domain does not carry the full translation symmetry, so the result is proved only in that limit (Section 3).
- The theorem is an equivalence, so it cuts both ways: a target that is not translation equivariant cannot be represented by a convnet without pooling however large it is, which is the continuum-limit form of [[Weight sharing breaks the universality of a convolutional network at every depth]].
- The receptive field is fixed and arbitrary in the statement: the theorem does not say how wide a window the target needs, and it gives no rate and no bound on the number of samples.
- The source writes the signal in bold `\mathbf{\Phi}` and the target as `$f$`; this wiki reads them as $\Xi$ and $\mathrm{target}$, as in [[Signal on a grid and its translation]].