---
type: paper
title: "Enhancing Neural Training via a Correlated Dynamics Model"
authors: [Jonathan Brokman, Roy Betser, Rotem Turjeman, Tom Berkov, Ido Cohen, Guy Gilboa]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2312.13247"
summary: "Finds in experiments that the courses of all weights of a network during training can be replaced by scaled and shifted copies of about ten of them or fewer, without loss of test accuracy."
review: draft
---

## What it shows

Each weight of a network traces a curve over the epochs of training. The paper observes that these curves fall into very few groups, and that the curves in one group are strongly correlated (Hypothesis 1). The authors call the groups modes. In each mode one weight is the reference, and every other weight of the mode is modelled as a scaled and shifted copy of it:

$$w_i(t)\approx\alpha_i\,v_j(t)+\beta_i\qquad\text{for every weight }i\text{ in mode }j\qquad\text{(Eq. 2)}.$$

The authors store the weights once per epoch and sample some of them, typically 1000. They cluster these by the absolute value of their correlation and fit the two coefficients of every weight by least squares (Section 3.2).

- **Number of modes.** The authors report that ten or fewer are enough in most cases (Section 3.1). Their main experiments use between 2 and 10, for residual networks, a vision transformer and others on image classification (Table 6). These numbers were not optimized.
- **Quality.** The measure is the test accuracy of the network with the modelled weights. It is as high as that of the trained network or slightly higher. For a residual network with 18 layers on CIFAR-10 it is about 92% with 1, 2, 5 or 10 modes (Table 4).
- **Early choice.** The reference weights and the groups can be fixed after 20 to 40 epochs. Only the coefficients are updated after that (Section 3.3, Table 6).
- **Uses.** The model can replace some weights while training goes on (Section 3.4), and it reduces the communication in federated learning (Section 4).

With $M$ modes, the modelled weights stay in an affine space of at most $M$ dimensions during the whole run. This follows from Eq. (2).

> [!notation]
> - $\alpha_i$ — the scale of weight number $i$, constant in time, `a_i` in the paper.
> - $\beta_i$ — the shift of weight number $i$, constant in time, `b_i` in the paper.
> - $v_j$ — the course of the reference weight of mode $j$, `w_m` in the paper.
> - $M$ — the number of modes.

## Limits

- The hypothesis rests on experiments. The paper has no theorem that explains it.
- High accuracy does not mean that the weights are recovered. The mean squared error of the weights falls only slowly with the number of modes: in Fig. 12c, by roughly a sixth between 1 and 100 modes. The paper calls this error very low (Appendix B), but does not compare it with the size of the changes in the weights.
- The paper gives no law for how the error falls with the number of modes. It does not show an exponential decay.
- The modelled courses are smoother than the real ones (Appendix A.1). So the model leaves out part of the motion.
- The reference courses are taken from the run. The model describes a run and does not predict it from the start.
- The curves have one point per epoch. The experiments are mostly on image tasks of small or moderate size.

This note describes the second arXiv version, of July 2024, which is marked as the conference paper.
