---
type: paper
title: "Agnostic Learning of Arbitrary ReLU Activation under Gaussian Marginals"
authors: ["Anxin Guo", "Aravindan Vijayaraghavan"]
year: 2025
venue: "Proceedings of the 38th Conference on Learning Theory (COLT 2025), PMLR 291:2592-2631"
arxiv: "2411.14349"
summary: Gives a polynomial-time statistical query algorithm for agnostic learning of a ReLU neuron with arbitrary bias under Gaussian marginals, and proves a lower bound for correlational statistical query algorithms.
review: draft
---

## What it shows

> [!notation]
> - $\mathsf{OPT}$ — the loss of the best-fit ReLU neuron over weight norm at most $w_{\max}$ and arbitrary bias.
> - $w_{\max}$ — the bound on the Euclidean norm of the best-fit weight vector.
> - $c$ — the bias of the ReLU neuron.
> - $\alpha$ — the constant approximation factor of the statistical query algorithm.
> - $\varepsilon$ — the additive accuracy parameter.
> - $\delta$ — the failure probability of the output neuron.
> - $F$ — the function of the lower bound that tends to infinity as its argument tends to zero.

- Considers a ReLU neuron $\sigma(\langle x, w \rangle + c)$ with arbitrary bias $c \in \mathbb{R}$, squared loss $L(w,c)$ over a joint distribution $\mathcal{D}$ whose input marginal is $\mathcal{N}(0, I_d)$, and $\mathsf{OPT}$ the best loss over $w$ with $\lVert w \rVert \le w_{\max}$ and arbitrary $c$; the setting is agnostic (Section 1, Eq. (2)).
- Theorem 1.1: there is a constant $\alpha$ such that for every $w_{\max}>0$, Algorithm 1 is a statistical query algorithm running in time and using samples polynomial in $d$, $1/\varepsilon$, $1/\delta$ and $w_{\max}$, and with probability at least $1-\delta$ outputs a ReLU neuron whose loss is at most $\alpha\,\mathsf{OPT} + \varepsilon$.
- The algorithm combines thresholded principal component analysis for a coarse initializer and a reweighted projected gradient descent stage; it is proper and does not fit the correlational statistical query framework (Section 1 and Section 3).
- Theorem 1.2: there is a function $F(\varepsilon)$ that tends to infinity as $\varepsilon \to 0$ such that for every $\varepsilon>0$ and every constant $\alpha \ge 1$, there is a family of distributions with $\mathsf{OPT} \le \varepsilon/\alpha$ on which any correlational statistical query algorithm achieving loss at most $\alpha\,\mathsf{OPT} + \varepsilon$ must use either $2^{d^{\Omega(1)}}$ queries or queries of tolerance $d^{-F(\varepsilon)}$.
- Since many variants of gradient descent under the squared loss are captured by the correlational statistical query model, the source interprets Theorem 1.2 as evidence for the suboptimality of gradient descent on a single ReLU neuron and the need for hybrid algorithms (Section 1).

## Limits

- The upper bound assumes Gaussian input marginals; the agnostic lower bound is for arbitrary-bias ReLU and correlational statistical query algorithms only, not for all algorithms.
- The theorem allows a free bias, which previous algorithms did not handle when the bias is very negative, and the approximation factor in Theorem 1.1 is some absolute constant $\alpha$, not necessarily $1+\eta$.
- The algorithm description uses population expectations; finite-sample versions and grid search over normalization parameters are analyzed in the appendix (Theorem F.1).
