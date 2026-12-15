---
type: result
summary: "For a squared loss and a noiseless task, the approximation error of a class enforcing a fraction of a compact group is at most the square of the group's diameter at that fraction, less the allowed equivariance error."
rigor: proved
kind: theorem
provenance: published
source: "[[petrache2023approximation]]"
locator: "Theorem 5.2"
assumes: ["[[A loss that detects a wrong label and a task that is solvable without noise]]", "[[The transformations act on the inputs with a bounded distortion]]", "[[The enforced symmetry keeps a fraction of the group]]", "[[Noiseless Lipschitz target function]]"]
independent-of: [initialization, algorithm, regime]
about: ["[[Approximate equivariance and sample size]]"]
quantity: ["[[Approximation error]]"]
models: []
architectures: []
review: draft
---

Let a compact Lie group or a finite group $G$ act with a bounded distortion, let the loss be the squared distance on a compact label space, and let the task be deterministically solvable with a Lipschitz target $f^\star$. For every fraction $\sigma_{\mathrm{sym}} \in (0, 1]$ of the group and every allowed equivariance error $\varepsilon_{\mathrm{eq}} > 0$, the family of predictor classes whose $\varepsilon_{\mathrm{eq}}$-stabilizer holds at least a $\sigma_{\mathrm{sym}}$ fraction of the group contains a member whose approximation error is at most

$$\mathrm{App} \le \Bigl(\max\bigl\{ \mathrm{iso}(G)\, \mathrm{dis}\, (1 + \mathrm{lip}(f^\star))\, \sigma_{\mathrm{sym}}^{1/\mathsf{ddim}(G)} - \varepsilon_{\mathrm{eq}},\ 0 \bigr\}\Bigr)^2 ,$$

for a constant $\mathrm{iso}(G)$ of the group alone. The bias of enforcing the symmetry is therefore the diameter, at the fraction $\sigma_{\mathrm{sym}}$, of the part of the group the enforced symmetry keeps, times how strongly the action moves the inputs and the target: it grows as more of the group is enforced, and it vanishes once the allowed equivariance error reaches that diameter.

```quote
Then, there exists a constant $C_{G}$ depending only on $G$ such that for all $\lambda\in(0,1]$ and $\epsilon>0$, there exists an element $\mathcal{F}\in\mathcal{C}_{\epsilon,\lambda}$ where for any data distribution $\mathcal{D}$, $y^{*}$ can be chosen Lipschitz with constant $\mathsf{Lip}(y^{*})$. We have [...] $\mathsf{AppErr}(\mathcal{F},\mathcal{D})\leq\left(\max\left\{C_{G}\ L^{\prime}\ (1+\mathsf{Lip}(y^{*}))\lambda^{1/\mathsf{ddim}(G)}-\epsilon,\ 0\right\}\right)^{2}.$ [...] The goal of the above result is to formalize the property that the approximation error guarantees of $\mathcal{F}$ will tend to grow as the amount of imposed symmetries grow, as measured by $\lambda$.
```

> [!notation]
> - $\mathsf{ddim}(G)$ — the doubling dimension of the group, which is its topological dimension for a compact Lie group.
> - $\mathrm{iso}(G)$ — the isodiametric constant of the group: a subset holding a $\sigma_{\mathrm{sym}}$ fraction of its measure has diameter at least $\mathrm{iso}(G)\, \sigma_{\mathrm{sym}}^{1/\mathsf{ddim}(G)}$.
> - $\mathrm{dis}$ — the constant of the bounded distortion of the action of the group on the inputs.
> - $\mathrm{lip}(f^\star)$ — the Lipschitz constant of the target.
> - $\sigma_{\mathrm{sym}}$ — the fraction of the group the enforced symmetry keeps, written $\lambda$ by the source.
> - $\varepsilon_{\mathrm{eq}}$ — the equivariance error the enforced symmetry allows, written by the source with the plain epsilon of its own notation.
> - $G$ — the set of transformations of the inputs and of the labels; a group when $\varepsilon_{\mathrm{eq}} = 0$, and in general not.
> - $\mathrm{App}$ — the approximation error of a class: the smallest risk over the class against the smallest risk over every measurable predictor.

## Proof

[[petrache2023approximation]], Theorem 5.2, from Proposition 5.1 and the isodiametric inequality (5.1) of the source, proved in Appendix A of the paper. Proposition 5.1 bounds the approximation error of a class by a mean over orbit representatives of the excess of the data's equivariance error beyond $\varepsilon_{\mathrm{eq}}$; the isodiametric inequality turns a lower bound on the measure of the $\varepsilon_{\mathrm{eq}}$-stabilizer into a lower bound on its diameter, and the Lipschitz target converts that diameter into the bound above.

## Remarks

- The statement is an upper bound on the approximation error of *some* class of the family the source writes with a calligraphic C for the classes of a given allowed error and kept fraction, not of every one: a class whose stabilizer is spread over the group rather than concentrated in a small-diameter set can do better. The source conjectures that the bound is sharp up to a constant factor, and states this as a conjecture of its own.
- The bound does not depend on where the data lie: the symmetry defect enters through the target's Lipschitz constant and the geometry of the group, not through the distribution of the inputs.
- The exponent $1/\mathsf{ddim}(G)$ is where the dimension of the group enters the bias: enforcing a fraction of a one-dimensional group such as the circle costs linearly in that fraction, and a fraction of a group of large doubling dimension costs much less.
- Under the assumptions on the loss and on the task, the approximation error is the bias of the enforced symmetry and the generalization error of [[Enforcing an approximate symmetry lowers the generalization error by the number of transformations it keeps]] is its variance; the two together are the performance error bounded by Theorem 6.1 of the source.