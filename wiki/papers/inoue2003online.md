---
type: paper
title: "On-Line Learning Theory of Soft Committee Machines with Correlated Hidden Units - Steepest Gradient Descent and Natural Gradient Descent -"
authors: [Masato Inoue, Hyeyoung Park, Masato Okada]
year: 2003
venue: "Journal of the Physical Society of Japan 72(4), 805-810"
doi: 10.1143/JPSJ.72.805
arxiv: "cond-mat/0212006"
summary: Shows that the plateau of on-line learning in a soft committee machine is a saddle of the order-parameter equations, that it lengthens as the teacher units become more correlated, and that natural gradient descent avoids it.
review: draft
---

## What it shows

- Studies a soft committee machine, a two-layer network whose second-layer weights are all fixed to one, whose teacher has $M$ hidden units and whose student has $K$ units, trained by on-line learning on inputs drawn from the standard normal distribution in dimension $N$, in the limit $N\to\infty$ (Section II).
- Writes the generalisation error as a function of the order parameters alone — the overlap matrices $Q$ of the student units with each other, $R$ with the teacher units and $T$ of the teacher units with each other — and for the erf activation gives it in closed form (Section III.1, Eq. (41)).
- Derives the ordinary differential equations of the order parameters for gradient descent and for natural gradient descent (Section III.2).
- Reports that the plateau of the learning curve forms around a saddle of these equations, caused by the permutation symmetry of the hidden units, and that in gradient descent the plateau is prolonged as the correlation of the teacher weight vectors rises, by about $O(\kappa^{-3})$ in the angle $\kappa$ between them (Sections IV and V, Figure 2).
- Shows that with natural gradient descent and a small enough learning rate almost no plateau occurs at any teacher correlation, because the student weight vectors are repelled from the saddle rather than attracted to it (Sections IV and V).

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here $K_1$ counts units, not a kernel.
> - $Q$ — the matrix of overlaps between two student units, written `Q` in the paper.
> - $T$ — the matrix of overlaps between two teacher units, written `T` in the paper.
> - $\kappa$ — the angle between two teacher weight vectors.

## Limits

- The analytic results near the saddle are derived for $K=M=2$ and for initial conditions that preserve the symmetry between the two student units; the source checks them against a simulation with $N=1000$ and unrestricted initial conditions (Section IV).
- The description of the dynamics by the order-parameter equations is the statistical-mechanics approximation that the source summarises, not a theorem about the finite-$N$ process.
- The result is about a two-layer network with a fixed second layer, on Gaussian inputs, and with a noiseless teacher; the source's experiments use the erf activation.
