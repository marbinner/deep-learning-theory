---
type: paper
title: "Phenomenology of Double Descent in Finite-Width Neural Networks"
authors: [Sidak Pal Singh, Aurelien Lucchi, Thomas Hofmann, Bernhard Schölkopf]
year: 2022
venue: "ICLR 2022"
arxiv: "2203.07337"
summary: "A population-risk lower bound from influence functions depends on the smallest nonzero Hessian eigenvalue at the optimum, which falls near the interpolation peak of finite-width networks."
review: draft
---

## What it shows

- Expresses the population risk of an empirical risk minimizer through an add-one-in influence-function calculation (Theorem 3) and bounds it from below by the expected one-sample training loss $\widetilde{\mathcal{L}}_S(\theta^\star)$ plus a term inversely proportional to the smallest nonzero eigenvalue $\mu_{\mathrm{nz}}(H)$ of the Hessian of the training loss at the optimum (Theorem 4), under Assumption A1, in the limit $\lambda\to 0$ of no external regularization and with a single output; the squared-loss bound of Theorem 5 additionally assumes A2–A4.
- Specializes to the squared loss to obtain a lower bound that diverges near $\sqrt{n} = c\sqrt{p}$ (Theorem 5), and reads the interpolation threshold as the transition where the rank of the Hessian at the optimum starts being determined by the number of samples rather than the number of parameters: $p \approx K n$ for the squared loss with $K$ targets and $p \approx n$ for cross-entropy, where the entire Hessian is observed to vanish at the threshold (Section 5, Fact 6).
- Reports experiments on downscaled MNIST with two- and three-layer fully connected ReLU networks and on CIFAR-10 and MNIST with two-layer fully connected ReLU networks, trained by SGD to convergence: the test loss peaks at the interpolation threshold and the minimum nonzero Hessian eigenvalue falls toward zero in the same neighborhood (Section 4.3 and Appendix C).
- Shows in a linear regression example that adding redundant, linearly dependent input features moves the interpolation threshold away from the raw number of input features and that it follows the effective rank instead (Appendix C.11.3, Figure 15).

> [!notation]
> - $\mu_{\mathrm{nz}}(H)$ — the smallest nonzero eigenvalue of the Hessian $H$ at the optimum.
> - $\widetilde{\mathcal{L}}_S(\theta^\star)$ — the expected one-sample training loss of the source's Theorem 3, evaluated at $\theta^\star$.
> - $c$ — the constant in the source's Theorem 5.

## Limits

- Assumptions A2–A4 are stated as empirically motivated properties of the Hessian at the optimum and at initialization rather than proved for arbitrary networks; the source calls the practical applicability of the lower bounds an open area and describes the cross-entropy observations and the "vanishing Hessian hypothesis" as directions for further work (Sections 4 and 5).
- The empirical Hessian spectra are computed at converged networks and small enough to allow the full Hessian; no experiment measures training trajectories before convergence.
- The result does not characterize the width at which the peak occurs for a feature-learning network in closed form, and it does not give a predictor from early training.
