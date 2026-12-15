---
type: assumption
summary: "The learning rate, the width, the initialization scale and the batch size are scaled with the dimension d within the bounds of Assumption 3.1, and the spurious correlation strength vanishes with d."
axis: regime
source: "[[labonte2026sgd]]"
locator: "Assumption 3.1"
review: draft
---

Training a two-layer ReLU network on the hypercube data runs under the scalings of Assumption 3.1 of [[labonte2026sgd]]: the learning rate $\eta$ between $\log(d)d^{-C}$ and $\log^{-3}(d)$, the width $\mathrm{p}$ between $\log^{5}(d)$ and $d^{C}$, the initialization scale $\mathrm{s}$ between $d^{-C/2}$ and $\log^{-5C}(d)$, the batch size much larger than $d\log^{6}(d)\mathrm{s}^{-2}$, and the spurious correlation strength $\mathrm{q} \ll \log^{-1}(d)$, all for one large enough constant $C > 0$. The last bound makes the minority group of the data of [[A spurious correlation of strength lambda in an XOR task on the Boolean hypercube]] have vanishing probability: the extreme-correlation regime.

```quote
We require the following for large enough constant $C>0$: the learning rate $\log(d)d^{-C}\ll\eta\ll\log^{-3}(d)$, the width $\log^{5}(d)\ll p\ll d^{C}$, the initialization scale $d^{-C/2}\ll\theta\ll\log^{-5C}(d)$, the batch size $m\gg d\log^{6}(d)\theta^{-2}$, and the spurious correlation strength $\lambda\ll\log^{-1}(d)$.
```

> [!notation]
> - $\mathrm{p}$ — the width of the two-layer ReLU network: the source's $p$; the wiki's $p$ is the number of trainable parameters, so this note writes the width upright.
> - $\mathrm{s}$ — the scale of the uniform initialization of the first-layer weights (Section 2.2 of [[labonte2026sgd]]); the source writes it $\theta$ and the wiki's $\theta$ names all parameters, so this note writes the scale upright.
> - $C$ — one large enough constant that every bound in this note is stated with; the same $C$ in each bound, as in the source.

## Remarks

- The extreme-correlation bound $\mathrm{q} \ll \log^{-1}(d)$ is what the source's Remark 3.4 says its Phase II analysis needs; its Phase I analysis holds with constant strength, so the bound is a condition of the theorem rather than of the phenomenon.
- The two regimes of the initialization scale give the two iteration counts of Theorem 3.2: a polylogarithmic inverse power of $d$ needs a $\log\log$ factor fewer iterations than an inverse polynomial power.
- The batch size must be much larger than $d\log^{6}(d)\mathrm{s}^{-2}$; with the polynomial initialization scale this is a large polynomial batch size, which the source's Remark 3.3 notes.