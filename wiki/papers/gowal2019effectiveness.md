---
type: paper
title: "On the Effectiveness of Interval Bound Propagation for Training Verifiably Robust Models"
authors: [Sven Gowal, Krishnamurthy Dvijotham, Robert Stanforth, Rudy Bunel, Chongli Qin, Jonathan Uesato, Relja Arandjelovic, Timothy Mann, Pushmeet Kohli]
year: 2019
venue: "Proceedings of the IEEE/CVF International Conference on Computer Vision (ICCV 2019), pp. 4842-4851"
arxiv: "1810.12715"
summary: Trains feedforward networks with a loss built on interval bound propagation and reports verified l-infinity error rates on MNIST, CIFAR-10, SVHN and downscaled ImageNet.
review: draft
---

## What it shows

- Formulates verification of a feedforward network against $\ell_\infty$ perturbations around an input as an optimization problem (Section 3, Eqs. 2 to 4), and constructs interval bound propagation (IBP) as an upper bound on the worst-case violation of a linear specification by propagating axis-aligned intervals through affine layers and element-wise monotone activations (Section 3, Eqs. 5 to 8).
- Shows that the bound on the logit difference between the true class and any other class is the upper bound on the other class minus the lower bound on the true class (Section 3), and proposes a training loss that mixes the clean cross-entropy with the cross-entropy on the worst-case logits (Eq. 12), together with a curriculum that ramps the perturbation radius and the weight on the specification loss (Section 3).
- Reports verified error rates on MNIST, CIFAR-10 and SVHN for networks trained with IBP, obtaining 2.23% on MNIST at perturbation radius 0.1, 8.05% on MNIST at 0.3 and 67.96% on CIFAR-10 at $8/255$ (Section 4, Table 4), and reports a non-vacuous verified error rate of 93.87% on downscaled ImageNet at $1/255$ (Table 2).
- Reports that for the IBP-trained models the bound computed by IBP alone is close to the bound obtained by the MIP/LP cascade, with timeouts counted as attackable, on several datasets and radii (Section 4.3, Table 3).

## Limits

The published version appears under the title "Scalable Verified Training for Provably Robust Image Classification" (ICCV 2019). The verification method is an incomplete over-approximation: it certifies robustness when the propagated bound satisfies the specification and may fail to certify a network that is in fact robust. The main experiments are on image classification with $\ell_\infty$ perturbations, and the ImageNet experiment uses images downscaled to $64\times64$; the certified error rates are for the specific architectures, training schedules and perturbation radii reported. The paper says more sophisticated relaxations are not needed to reach tight bounds once the network is trained with IBP, which is an empirical finding rather than a theorem.
