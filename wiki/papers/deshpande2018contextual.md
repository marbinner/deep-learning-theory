---
type: paper
title: "Contextual Stochastic Block Models"
authors:
  - Yash Deshpande
  - Andrea Montanari
  - Elchanan Mossel
  - Subhabrata Sen
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018), 8581-8593"
arxiv: "1807.09596"
summary: Introduces the contextual stochastic block model, a sparse graph with Gaussian node covariates, predicts its detection threshold by the cavity method and proves it for large average degree.
review: draft
---

## What it shows

- The model: an adjacency matrix whose edge probability is $c_{\mathrm{in}}/n$ inside a planted two-cluster partition and $c_{\mathrm{out}}/n$ across, together with covariate vectors $b_i = \sqrt{\mu/n}\, v_i u + Z_i/\sqrt{p}$ that are positively correlated inside a cluster, with $c_{\mathrm{in}} = d + \lambda\sqrt{d}$ and $c_{\mathrm{out}} = d - \lambda\sqrt{d}$ (Eqs. (1)-(3)).
- A cavity prediction (Claim 3) that the latent partition can be weakly recovered if and only if $\lambda^2 + \mu^2/\gamma > 1$, where $\gamma$ is the limit of $n/p$; this interpolates between the stochastic block model threshold $\lambda \ge 1$ and the spiked covariance threshold $\mu > \sqrt{\gamma}$ (Theorems 1 and 2, cited as prior work).
- A rigorous confirmation for large average degree $d$ (Theorem 4): the same threshold holds up to a term $o_d(1)$ that vanishes as $d \to \infty$, in the limit $p, n \to \infty$ with $p/n \to 1/\gamma$.
- A Gaussian observation model in which the graph entries are Gaussian instead of Bernoulli (Eqs. (8), (9)), for which the threshold $\lambda^2 + \mu^2/\gamma = 1$ is proved exactly (Theorem 6): below it no estimator has correlation with the partition, and above it the top eigenvector of $M(\xi_\star) = A + \frac{2\mu^2}{\lambda^2\gamma^2\xi} B^\top B + \frac{\xi}{2} I_n$ does.
- Universality (Theorem 5): as $d \to \infty$ the mutual information and the MMSE of the graph model converge to those of the Gaussian observation model.
- A linearized belief-propagation / AMP algorithm (Eqs. (13)-(16)) whose density evolution is unstable exactly when $\lambda^2 + \mu^2/\gamma > 1$ (Lemma 8), and numerical experiments in which the algorithm reaches the predicted threshold (Section 6).

> [!notation]
> - $c_{\mathrm{in}}$, $c_{\mathrm{out}}$ — the within- and across-cluster edge probabilities, scaled by $n$.
> - $A^G$ — the adjacency matrix of the observed graph; $B$ — the $p \times n$ covariate matrix.
> - $v$ — the planted two-cluster assignment, a vector in $\{\pm 1\}^n$.
> - $u$ — the latent direction shared by the covariates of a cluster.
> - $Z_i$ — the covariate noise of node $i$, with independent standard normal entries.
> - $G$ — the graph whose adjacency matrix is $A^G$.
> - $\gamma$ — the limit of $n/p$ in the proportional limit of the model: the source writes $p/n \to 1/\gamma$ and, in Appendix A, the aspect ratio $n/p = \gamma$.
> - $\mu$ — the covariate signal strength.
> - $M$ — the matrix whose top eigenvector is the spectral estimator of Theorem 6.
> - $\xi$ — the positive parameter of the matrix $M(\xi)$, chosen to minimize its largest eigenvalue.
> - $\xi_\star$ — the minimizer of $\lambda_{\max}(M(\xi))$ in the spectral estimator of Theorem 6.

## Limits

- The sharp threshold for the original graph model is a cavity prediction; the rigorous statements hold only for large average degree $d$ (Theorem 4), and the exact threshold is proved for the Gaussian observation model (Theorem 6).
- Theorems 1 and 2, the two corner cases the prediction interpolates between, are results of other papers and are cited, not proved, in this paper.
- The model has two balanced clusters, known parameters $d$, $\lambda$, $\mu$, and covariates drawn from one Gaussian direction; the source does not state results for more clusters, unknown parameters, or non-Gaussian covariates.
- The algorithm of Section 4 is analyzed through its density evolution, which is a prediction; the numerical experiments are at fixed finite size ($n = 800$, $p = 1000$).