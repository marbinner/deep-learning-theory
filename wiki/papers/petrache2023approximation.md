---
type: paper
title: "Approximation-Generalization Trade-offs under (Approximate) Group Equivariance"
aliases: ["Approximation-Generalization Trade-offs under (Approximate) Group Equivariance"]
authors: ["Mircea Petrache", "Shubhendu Trivedi"]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2305.17592"
summary: "PAC bounds showing that enforcing an approximate or partial symmetry lowers the generalization error, and that the enforced symmetry balancing that gain against the approximation error matches the symmetry of the data."
review: draft
---

## What it shows

- Section 4, Proposition 4.1 and Theorem 4.4: for a bounded loss and $n$ i.i.d. samples, restricting the hypothesis class from $\mathcal{F}$ to the functions that are equivariant up to an error $\varepsilon_{\mathrm{eq}}$ under a set of transformations — which need not be a group — bounds the generalization error of the original class by $2 \varepsilon_{\mathrm{eq}}$, the price of the approximate equivariance, plus a term that falls with the sample size $n$ and with the number of transformations of the ambient group that hold to within $\varepsilon_{\mathrm{eq}}$: like $(|\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}| n)^{-1/2}$ for a finite group satisfying the source's extra condition and $(|\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}| n)^{-1/d_0}$ otherwise, $d_0$ being the dimension of the space of orbit representatives.
- Section 5, Proposition 5.1 and Theorem 5.2: for a squared loss, a compact label space and a task that is deterministically solvable, the approximation error of a class that may break the symmetry by a fraction $\sigma_{\mathrm{sym}}$ of the group is at most $\bigl(\max\{\mathrm{iso}(G)\, \mathrm{dis}\, (1 + \mathrm{lip}(f^\star))\, \sigma_{\mathrm{sym}}^{1/\mathsf{ddim}(G)} - \varepsilon_{\mathrm{eq}},\, 0\}\bigr)^2$, for a constant $\mathrm{iso}(G)$ of the group alone: the bias of enforcing the symmetry is the symmetry defect of the data, read through $\sigma_{\mathrm{sym}}$.
- Section 6, Theorem 6.1: adding the two, the performance error of the class — the generalization error plus the approximation error — is bounded by that approximation term plus a term that falls in the sample size at fixed $\sigma_{\mathrm{sym}}$, like $(n \sigma_{\mathrm{sym}})^{-1/2}$ or $(n \sigma_{\mathrm{sym}})^{-1/d_0}$; optimizing the bound over $\sigma_{\mathrm{sym}}$ at $\varepsilon_{\mathrm{eq}} = 0$ gives a unique minimizer $\sigma_{\mathrm{sym}}^\star$, which Appendix A.4 writes in closed form; the printed formula of the first branch carries the factor $n^{-\mathsf{ddim}(G)/(\mathsf{ddim}(G) + 2)}$, a negative power of the sample size, and the source states no direction of the movement of the optimum with $n$. The paper reads the existence of the minimum as making precise the intuition that the best model is the one whose symmetry aligns with the symmetry of the data.

> [!notation]
> - $\mathcal{Z}$ — the space of input–label pairs the transformations act on: $\mathcal{Z} = \mathcal{X} \times \mathcal{Y}$, with the distance the two carry.
> - $\varepsilon_{\mathrm{eq}}$ — the equivariance error the enforced symmetry allows: a transformation of the ambient set belongs to the enforced symmetry when its equivariance error on the class is at most $\varepsilon_{\mathrm{eq}}$. The source writes this quantity with the plain epsilon of its own notation.
> - $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ — the set of transformations whose equivariance error on the class is at most $\varepsilon_{\mathrm{eq}}$; for $\varepsilon_{\mathrm{eq}} = 0$ it is a subgroup.
> - $\mathrm{ee}$ — the equivariance error of a function under a transformation: the supremum distance between the transformed function and the function itself.
> - $g$ — an element of the ambient set of transformations acting on the inputs and on the labels.
> - $G$ — the set of transformations of the inputs and of the labels; a group when $\varepsilon_{\mathrm{eq}} = 0$, and in general not.
> - $\sigma_{\mathrm{sym}}$ — the fraction of the ambient group that the enforced symmetry keeps: the classes of Theorems 5.2 and 6.1 are those whose $\varepsilon_{\mathrm{eq}}$-stabilizer has at least $\sigma_{\mathrm{sym}}$ times the measure of the group. The source writes this quantity $\lambda$; the wiki keeps $\lambda$ for a penalty strength.
> - $\sigma_{\mathrm{sym}}^\star$ — the value of $\sigma_{\mathrm{sym}}$ that minimizes the bound of Theorem 6.1 at $\varepsilon_{\mathrm{eq}} = 0$.
> - $d_0$ — the dimension of the space of orbit representatives of the enforced transformations: the dimension of $\mathcal{Z}$ less the dimension of the group.
> - $\mathsf{ddim}(G)$ — the dimension of the ambient group the bounds read: its doubling dimension (the base of the covering numbers), which for a compact Lie group is its topological dimension, a hypothesis of Theorem 5.2, and which the source never claims is the doubling dimension for a discrete one.
> - $\mathrm{iso}(G)$ — the isodiametric constant of the group: a subset holding a fraction $\sigma_{\mathrm{sym}}$ of its measure has diameter at least $\mathrm{iso}(G)\, \sigma_{\mathrm{sym}}^{1/\mathsf{ddim}(G)}$.
> - $\mathrm{dis}$ — the constant of the bounded distortion of the action of the group on the inputs: how far the action moves an input per unit the transformation moves in its own space.
> - $\mathrm{lip}(f^\star)$ — the Lipschitz constant of the target: the largest factor by which the target stretches the distance between two inputs.
> - $\mathrm{loss}$ — the half-width of the interval the losses take: $\mathrm{loss}/2$ in the generalization bound of Section 4 and $\mathrm{loss}$ in Theorem 6.1. The source writes it with the letter the wiki reserves for a bound on loss values.
> - $\mathrm{Gen}$ — the generalization error of the class on the sample: the largest gap between the risk and the empirical risk over the class.
> - $\mathrm{App}$ — the approximation error of the class: the smallest risk over the class against the smallest risk over every measurable predictor.
> - $\mathrm{Perf}$ — the performance error of the class: the sum of the two above.

## Limits

The function class of the source is the class of [[Notation for data and models]], taken to be the losses $\ell(\widetilde f(x), y)$ of the predictors $\widetilde f$ of the class, $1$-Lipschitz with values in an interval; the wiki's symbol for it is used here unchanged.

- The bounds are PAC-style bounds for a hypothesis class, with Rademacher complexities and covering numbers. The paper analyzes no architecture, optimizer or training trajectory, and its constants hide the dependence on the class.
- The optimal $\sigma_{\mathrm{sym}}^\star$ is read off a bound and not measured. The paper says its bounds "are not informative as $\lambda \to 0$ for the continuous group case", traces this to the covering assumption (4.7), and lists sharper data-dependent bounds and model-specific bounds as future work.
- The approximation error of Theorem 5.2 bounds the risk of the best function of the class at the population level; what an algorithm trained on $n$ samples reaches is the bound of Theorem 6.1, which carries the slack of the covering-number argument.
- The equivariance error of a function is a supremum over the whole input space (equation B.1), a worst-case quantity that stays large when the symmetry holds only approximately on most of the data.
- The covering machinery needs the set of transformations to be a bounded metric space of controlled doubling dimension. The paper names the permutation group on many letters and the group of two-element shifts on many coordinates as groups its results do not cover.
