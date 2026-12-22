---
type: paper
title: "A “feature ODE” describing the learning behavior of shallow MLPs on simple functions"
authors: [Joseph Turnbull, Berkan Ottlik, Jamie Simon]
year: 2026
venue: "arXiv preprint"
arxiv: "2610.25652"
summary: "Proposes a few scalar equations, one weight for each input direction and one for each target term, that describe how a wide two-layer network learns Hermite polynomials and staircases of Gaussian inputs with uneven variances."
review: draft
---

## What it shows

- **A reduced model.** A two-layer network is replaced by polynomial regression on a trained linear map of the inputs. For Gaussian inputs with small variances and targets that meet a parity condition, its gradient flow reduces to one weight for each input direction and one output weight for each Hermite polynomial in the target. The authors call the result the feature ODE (Section 3).
- **A learning time.** For a target of one Hermite polynomial the equations give the time to learn it as an integral, with closed forms for many polynomials up to degree six (Section 3 and Appendix D): [[A reduced model of a two-layer network gives the time to learn a Hermite polynomial as an integral over the output weight]].
- **Staircases.** For targets such as $z_1+z_1z_2$ the equations give a loss curve with one step for each term, and networks roughly follow it (Figs. 3 and 4).
- **Where the model stops.** It has no single units. On a sum of two quadratic terms a group of about 500 of 8000 units grows ahead of the others and the network learns earlier than the model says (Section 4 and Appendix E, Fig. 8).

> [!notation]
> - $z_1$, $z_2$ — input coordinates scaled to variance one.

## Limits

- The chain of approximations from the network to the equations is not a proof, and the authors say so. The agreement is checked in experiments.
- The comparison of learning times covers linear and quadratic targets. Cubic and higher targets took too long to train (Appendix A).
- The staircase of steps appears only if the variances of the directions differ by large factors (Appendix A).
