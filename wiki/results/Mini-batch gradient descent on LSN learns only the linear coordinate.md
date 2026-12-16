---
type: result
summary: "A one-hidden-layer ReLU network trained by mini-batch gradient descent on LSN puts its weight on the linear coordinate and leaves the equally predictive 3-slab coordinate at initialization scale."
rigor: proved
kind: theorem
provenance: published
source: "[[shah2020pitfalls]]"
locator: "Theorem 1"
assumes: ["[[LSN dataset]]", "[[One-hidden-layer ReLU network with a fixed random readout]]", "[[Small Gaussian initialization of the hidden weights]]", "[[Linear hinge loss]]", "[[Mini-batch gradient descent with full-sample batches]]", "[[Sample size between quadratic and polynomial in the dimension]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Feature discovery under competition]]", "[[Simplicity bias]]"]
shows: []
review: draft
---

Consider the LSN data of [[LSN dataset]], the one-hidden-layer ReLU network of [[One-hidden-layer ReLU network with a fixed random readout]], the initialization of [[Small Gaussian initialization of the hidden weights]], the [[Linear hinge loss]], the optimizer of [[Mini-batch gradient descent with full-sample batches]], and the sizes of [[Sample size between quadratic and polynomial in the dimension]]. After $O(1)$ iterations the network has test error at most $1/\mathrm{poly}(d)$ and, with probability greater than $1-1/\mathrm{poly}(d)$, its hidden weights satisfy

$$|w_{1j}|=\frac{2}{\sqrt{k}}\Bigl(1-\frac{c}{\sqrt{\log d}}\Bigr)+O\Bigl(\frac{1}{\sqrt{dk}\log d}\Bigr), \qquad |w_{2j}|=O\Bigl(\frac{1}{\sqrt{dk}\log d}\Bigr), \qquad \lVert w_{3:d,j}\rVert=O\Bigl(\frac{1}{\sqrt{k}\log d}\Bigr).$$

Thus the network relies on the linear coordinate and leaves the 3-slab coordinate at its initialization scale, although both coordinates predict the label exactly.

```quote
Let $f(x)=\sum_{j=1}^{k}v_{j}\cdot\textrm{ReLU}(\sum_{i=1}^{d}w_{i,j}x_{i})$ denote a one-hidden-layer neural network with $k$ hidden units and ReLU activations.
Set $v_{j}=\pm\nicefrac{{1}}{{\sqrt{k}}}$ w.p. $\nicefrac{{1}}{{2}}$ $\forall j\in[k]$.
Let $\{(x^{i},y^{i})\}^{m}_{i=1}$ denote i.i.d. samples from LSN where $m\in[cd^{2},d^{\alpha}/c]$ for some $\alpha>2$.
Then, given $d>\Omega(\sqrt{k}\log k)$ and initial $w_{ij}\sim\mathcal{N}(0,\frac{1}{dk\log^{4}d})$, after $O(1)$ iterations, mini-batch gradient descent (over $w$) with hinge loss, step size $\eta=\Omega{{(\log d)^{\nicefrac{{\scalebox{0.75}[1.0]{$-$}1}}{{2}}}}}$, mini-batch size $\Theta(m)$, satisfies: [...] The learned weights of hidden units $w_{ij}$ satisfy: [...] with probability greater than $1-\frac{1}{\textrm{poly}(d)}$.
```

> [!notation]
> - $c$ — a universal constant.
> - $\mathrm{poly}$ — a polynomial in the stated quantity.

## Proof

The source proves the theorem in Appendix F: it shows by induction that the hinge loss is active for all examples in a batch for $O(1/\eta)$ steps while the hidden weights on the linear coordinate grow larger than those on the slab and noise coordinates, then bounds the three coordinate blocks.

## Remarks

The theorem compares a linear coordinate and a 3-slab coordinate that are both perfectly predictive; it is not a statement about two features of unequal predictivity. It fixes the output weights and trains only the hidden layer, and it is specific to LSN, one hidden layer and hinge loss.
