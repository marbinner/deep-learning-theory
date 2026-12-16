---
type: result
summary: "Under extreme imbalance in the layer-peeled model, the vanilla loss gives minority collapse; tempering the features gives neural collapse; tempering the classifier opens the minority means, in each case when the global solution has a limit."
rigor: proved
kind: theorem
provenance: published
source: "[[lu2022importance]]"
locator: "Theorem 3"
assumes: ["[[Importance tempering]]", "[[Two groups of classes with different sample counts]]", "[[Groups are the classes under label shift]]"]
independent-of: [initialization]
models: []
architectures: []
shows: []
quantity: []
review: draft
---

Consider the unconstrained layer-peeled model of a $C$-class problem, with last-layer features ${\boldsymbol{H}}$ and classifier ${\boldsymbol{W}}$, and let the imbalance ratio $\rho := N_{\mathrm{maj}} / N_{\mathrm{min}} \to \infty$ between the majority and the minority classes, with the temperatures of [[Importance tempering with square-root-of-group-size temperatures minimizes the worst-group bound]], one temperature per class proportional to the square root of its group size. Then (Theorem 3 of the source, stated informally): (a) with the vanilla loss, if the global solution of the vanilla-loss problem (5) has a limit then the limit is a **minority collapse** solution — the classifiers of the minority classes coincide in the limit, so they cannot be told apart; (b) tempering the last-layer features ${\boldsymbol{H}}$ gives the neural collapse solution, the centered class means forming a simplex equiangular tight frame with pairwise cosines $-1/(C-1)$; (c) tempering the last-layer classifier ${\boldsymbol{W}}$, if the global solution of problem (7) has a directional limit, has directional limits of the minority class means with cosines $-1/(C/2 - 1)$ — the largest angles an equiangular frame allows, as the source argues in its Appendix C, whose opening notes that the non-convex problem's solutions do not lie in a compact set and leads it to "discuss the intuition" of the limiting classifier rather than prove the conclusion. The placement of the temperature decides what it fixes: on the features it equalizes all $C$ classes, on the classifier it opens only the minority classes ([[lu2022importance]], Theorem 3 and its Discussion).

```quote
Assume $R:=\frac{n_{A}}{n_{B}}\rightarrow\infty$ and select the temperature as Theorem 2 suggests, i.e. $\lambda_{j}=\sqrt{n_{j}}$. Then the following statements hold: [...] (a) If the global solution $({\boldsymbol{H}}^{\ast},{\boldsymbol{W}}^{\ast})$ of (5) has a limit, then the limit is a minority collapse solution, i.e. $\lim_{R\rightarrow\infty}w_{k}^{\ast}-w_{k^{\prime}}^{\ast}=0,\text{ for all }K/2<k<k^{\prime}\leq K.$ [...] (c) If the global solution of problem (7) has a directional limit, the directional limit of the global solution $({\boldsymbol{H}}^{\ast},{\boldsymbol{W}}^{\ast})$ of (7) satisfies $\lim_{R\rightarrow\infty}\cos(\bar{{{\boldsymbol{h}}}}_{k},\bar{{{\boldsymbol{h}}}}_{j})=-\frac{1}{\frac{K}{2}-1},\quad||\bar{{{\boldsymbol{h}}}}_{k}||=||\bar{{{\boldsymbol{h}}}}_{j}||,$ for all $K/2+1\leq k\not=j\leq K$.
```

> [!notation]
> - $\rho$ — the imbalance ratio $N_{\mathrm{maj}} / N_{\mathrm{min}}$ between the majority and the minority classes, taken to infinity; the source writes it `R` with the group sizes `n_A`, `n_B`.
> - $C$ — the number of classes; the first $C/2$ are the majority classes and the last $C/2$ the minority ones, as the source indexes them; it writes them $K$.
> - ${\boldsymbol{H}}$, ${\boldsymbol{W}}$ — the last-layer features and classifier of the layer-peeled model, in the source's bold.
> - $N_{\mathrm{maj}}$, $N_{\mathrm{min}}$ — the numbers of training points of the majority and of the minority classes.

## Remarks

- The theorem is about the global minima of the layer-peeled model in the extreme-imbalance limit, a top-down model of how overparameterized architectures extract features; the source checks it on Fashion MNIST in Figure 3, where the angles between the minority means approach $\arccos\bigl(-1/(C/2-1)\bigr)$ under classifier tempering (Section 3.3; the figure and its caption write the constant without the minus sign), and reports accuracies on CIFAR-10 in Table 1 rather than angles.
- Minority collapse is the phenomenon the source cites from its reference [36]: past an imbalance threshold, the minority classes become indistinguishable in their last-layer classifiers, which limits the performance on them; the theorem says that when the vanilla-loss solution has a limit it sits at that solution, and that tempering moves away from it.
- The source notes that importance weighting also mitigates minority collapse in its reference [36] but only when training is short: after long training the effect of importance weighting becomes negligible, while tempering is stated for fully trained networks (Section 3.3) — the same regime difference as [[Training to convergence with default regularization]].