---
type: assumption
summary: "Inputs are points of the Boolean hypercube with an XOR target on two coordinates and a linear spurious correlation of strength lambda on a third: the majority group follows the spurious coordinate with probability 1 - lambda."
axis: [data, target]
source: "[[labonte2026sgd]]"
locator: "Section 2.1"
review: draft
---

The inputs are points $x \in \{\pm 1\}^d$ drawn from the source's distribution, written by it as `P_d(lambda)`: the first two coordinates carry the target, the XOR formula $y(x) = -x_1 x_2$ with no label noise, and the third coordinate carries a spurious correlation of strength $\mathrm{q} \in (0, \tfrac{1}{2})$, where lower $\mathrm{q}$ means stronger correlation. With probability $\tfrac{1}{4} - \tfrac{\mathrm{q}}{4}$ each, the eight combinations in which the third coordinate agrees with the XOR of the first two occur (the **majority group** $\mathcal{X}_{\mathrm{maj}}$, of probability $1 - \mathrm{q}$), and with probability $\tfrac{\mathrm{q}}{4}$ each the eight in which it disagrees (the **minority group** $\mathcal{X}_{\mathrm{min}}$, of probability $\mathrm{q}$); the remaining $d - 3$ coordinates are uniform and independent. The analysis is rotationally invariant, so the same statements hold for any basis of the hypercube.

```quote
For simplicity, we detail our setting for an axis-aligned Boolean hypercube where the first three coordinates comprise the ground truth and spurious correlation. [...] Let $\lambda\in(0,\tfrac{1}{2})$ denote the strength of the spurious correlation, where lower $\lambda$ indicates stronger correlation. [...] The target function is the XOR formula on the first two dimensions, i.e., $y(\bm{x})\coloneqq y(\bm{z})\coloneqq-x_{1}x_{2}$ with no label noise.
```

> [!notation]
> - $\mathrm{q}$ — the strength of the spurious correlation between the label and the third coordinate: the minority group, in which the third coordinate disagrees with the XOR, has probability $\mathrm{q}$. Lower $\mathrm{q}$ is a stronger correlation, and $\mathrm{q} \ll \log^{-1}(d)$ is the extreme-correlation regime in which the proportion of the minority vanishes; constant $\mathrm{q}$ is the case outside the source's theory. The source writes it `\lambda`; this wiki writes it upright as $\mathrm{q}$ because a bare $\lambda$ is the penalty strength throughout the wiki.
> - $\mathcal{X}_{\mathrm{maj}}$, $\mathcal{X}_{\mathrm{min}}$ — the majority and the minority group of the hypercube: the points whose label equals, respectively opposes, the third coordinate.
> - $x_1$, $x_2$ — the two coordinates that carry the XOR target; $x_3$ the coordinate that carries the spurious correlation.
> - $\xi$ — the noise vector the source adds to each of the eight cases of the hypercube distribution: zero on the first three coordinates and uniform on $\{\pm 1\}^{d-3}$, independent of the signal and spurious coordinates.
> - $C$ — the large enough constant of the source's Assumption 3.1 and Theorem 3.2: the exponent of $d$ in the probabilities and in the scalings; the same $C$ in every bound, as in the source.

## Remarks

- The source writes the distribution by adding to each of the eight cases a noise vector $\xi$ that is zero on the first three coordinates and uniform on $\{\pm 1\}^{d-3}$, so that the noise coordinates are independent of the signal and spurious ones.
- The condition restricts the data and the target together: the target is the XOR on the first two coordinates, and the spurious correlation is a property of the same distribution. The source's strength parameter is the reciprocal of the usual group-imbalance parameter: a strength that is much smaller than the reciprocal of the log of the dimension is the "extreme" regime in which the minority proportion vanishes (Remark 3.4), and constant strength is the case its theory does not cover.
- The fully spurious predictor $f^{\mathrm{sp}}(x) = x_3$ has accuracy one on the majority group and zero on the minority group, which is what the source's main theorem drives a trained network to, to within $d^{-C}$ of those values.