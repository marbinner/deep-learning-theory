---
type: result
summary: For random data the fraction of unsatisfied constraints N Delta over N jumps discontinuously from zero to above 0.7 as the ratio P over N crosses the interval from 2.8 to 2.9.
rigor: empirical
provenance: published
source: "[[geiger2019jamming]]"
locator: "Section IV, Figure 6"
assumes: ["[[Hinge loss]]", "[[Inputs uniform on the sphere]]", "[[Proper initialization leads to zero loss]]"]
unreported: [target, algorithm]
shows: []
quantity: ["[[Fraction of unsatisfied training examples]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the training inputs be [[Inputs uniform on the sphere|uniform on the sphere]] of radius $\sqrt d$, the labels random $\pm 1$, and the network a fully connected network with [[Hinge loss]] trained to a global minimum. **As the ratio $P/N$ of examples to parameters crosses the interval $[2.8, 2.9]$, the fraction $N_\Delta/N$ of unsatisfied training examples jumps discontinuously, from essentially zero below the jump to a value above $0.7$ above it, at asymptotically long learning times; the paper reports the converged value as about $0.75$ in Section IV and as about $0.7$ when it compares with the MNIST value in Section VII.** The scatter of $N_\Delta/N$ against the loss is almost nil for every depth, as it is for the jamming of particles when quantities are plotted against the potential energy.

```quote
Figure 6: Behaviour near the transition for random data. (a) Number of unsatisfied constraints $N_{\Delta}$ per parameter $N$ as a function of $P/N$. [...] The data support a discontinuous jump in this quantity at some $P/N\in[2.8,2.9]$ at asymptotically long times. Indeed, outside that range the learning dynamics appear to have converged to zero for $r<2.8$, and to some value $>0.7$ for $P/N>2.9$. In the interval $P/N\in[2.8,2.9]$, data are still evolving in time. (b) $N_{\Delta}/N$ vs $\mathcal{L}$ follows a curve with almost no scatter for all $L=2,3,5$. This is similar to the jamming transition where finite size noise is eliminated when quantities are plotted against the potential energy, rather than the packing fraction [30].
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\varepsilon$ — the margin the [[Hinge loss]] asks of every example.

## Method

The source varies $P$ around the transition value at fixed architectures with $N\approx 8000$ and depths $L=2,3,5$, and plots $N_\Delta/N$ against $P/N$ for learning times from $3 \cdot 10^5$ steps up to $10^7$ steps. At asymptotically long times the quantity has converged to zero below $P/N = 2.8$ and to a value above $0.7$ above $P/N = 2.9$; inside the interval the data are still evolving.

## Remarks

The jump is a statement about the fraction of unsatisfied constraints per degree of freedom, the quantity that plays the role of the density in the jamming of particles. The source does not prove the discontinuity; it reads it off the data at asymptotically long times.
