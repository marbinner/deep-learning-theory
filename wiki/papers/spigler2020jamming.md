---
type: paper
title: "A jamming transition from under- to over-parametrization affects generalization in deep learning"
aliases: [spigler2020jamming, "A jamming transition from under- to over-parametrization affects loss landscape and generalization", capacity of fully connected networks]
summary: Argues from the stability of minima that a fully connected network cannot fit random data with fewer parameters than a constant fraction of the data, bounding the location of the transition from above, and locates it numerically.
authors: ["Stefano Spigler", "Mario Geiger", "Stéphane d'Ascoli", "Levent Sagun", "Giulio Biroli", "Matthieu Wyart"]
year: 2019
venue: "Journal of Physics A: Mathematical and Theoretical 52, 474001"
arxiv: "1810.09665"
doi: 10.1088/1751-8121/ab4c8b
url: https://arxiv.org/abs/1810.09665
review: draft
---

The companion theoretical paper to [[geiger2019jamming]]. It bounds the location of the jamming transition from above, from the stability of minima: a minimum of the hinge loss at positive training loss cannot be encountered when $N > P/C_0$, so the transition satisfies $N^\star \le P/C_0$; the bound is tested numerically on random data and on MNIST, where the transition is located numerically.

## What it shows

The paper predicts that for a fully connected network there is a constant $C_0$, the fraction of negative eigenvalues of the second part of the Hessian, such that local minima with positive training loss cannot be encountered when $N > P/C_0$; the transition at $N^\star(P)$ therefore satisfies $N^\star(P) \le P/C_0$. The prediction comes from a stability argument: at a minimum with positive loss, the first part of the Hessian has a zero space spanned by the gradients of the unsatisfied examples, and the second part has $N_-$ negative eigenvalues, so the two spaces must intersect, which bounds $N_\Delta$ from below by $N_-$. With the cusp fraction $\beta$ of the activation, equation $N_\Delta \ge N(C_0 - \beta)$ gives $N^\star \le P/(C_0 - \beta)$; for the rectified linear unit the source takes $C_0 = 1/2$ and measures $\beta \in (0.21, 0.25)$ at jamming, which gives the concrete bounds $N_\Delta \ge N/4$ and $N^\star \le 4P$. The main results are conjectural about the constant $C_0$: that the limiting spectrum of the second part of the Hessian has a finite fraction $C_0$ of negative eigenvalues for generic architectures and datasets, and that the fraction of unsatisfied constraints $N_\Delta/N$ jumps discontinuously at the transition. On MNIST, over-fitting is marked by a gap between the test error at the end of training and the minimum test error achieved during training, and the gap is largest at the transition, where $N$ scales as $N^\star(P)$.

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $N^\star$ — the number of parameters at which the loss obtained after training approaches zero as $N$ is increased: the location of the transition; for smaller $N$ the loss stalls at a positive value.
> - $C_0$ — the fraction of negative eigenvalues of the second part of the Hessian of the loss.
> - $N_-$ — the number of negative eigenvalues of the second part of the Hessian.
> - $\beta$ — the fraction of directions in parameter space along which the loss has a cusp.
> - $H_{\mathrm{0}}$ — the first part of the Hessian, the sum over unsatisfied examples of the outer product of the gradient of the overlap with itself.
> - $H_{\mathrm{p}}$ — the second part of the Hessian, the sum over unsatisfied examples of the overlap times the Hessian of the output.
> - $\Delta$ — the overlap of one training example, $1$ minus the label times the output.

## Limits

The paper's bounds are conjectural about the constant $C_0$: the statement that the spectrum of the second Hessian part has a finite fraction $C_0$ of negative eigenvalues is a conjecture, supported numerically for rectified linear units and hyperbolic tangent but not proved. The numerical part uses the hinge loss with margin $1$, and the analysis for rectified linear units is complicated by the cusps of the activation function; the location of the transition on real data is not predicted from first principles.
