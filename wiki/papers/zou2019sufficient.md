---
type: paper
title: "A Sufficient Condition for Convergences of Adam and RMSProp"
authors: [Fangyu Zou, Li Shen, Zequn Jie, Weizhong Zhang, Wei Liu]
year: 2019
venue: "IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR)"
arxiv: "1811.09358"
summary: "Gives a checkable condition on how the second-moment parameter and the base learning rate of a generic Adam scheme may decay, under standard non-convex assumptions, that makes its gradient residual converge to zero."
review: draft
---

## What it shows

- Under assumptions that the objective is bounded below, its gradient is Lipschitz, and the stochastic gradient is unbiased with uniformly bounded second moment, gives a sufficient condition on the decay of the parameters of a generic Adam scheme under which the gradient residual converges to zero, in expectation (Theorem 4) and with probability tending to one (Theorem 5), for a non-convex objective.
- The condition is a restriction on how the second-moment parameter and the base learning rate may move together. The paper shows that Adam with the second-moment parameter held at a constant below one gets only a bound that does not decay with the number of steps and does not guarantee convergence, and that convergence needs the second-moment parameter to tend to one; the variants proposed to fix the counterexamples of [[reddi2018convergence]] force the change of the inverse learning rate to be positive definite, and a family of parameter schedules gives convergence rates under the sufficient condition (Corollary 10, under the sufficient condition of Corollary 9).
- Shows that the generic Adam scheme can be reshaped as a weighted AdaGrad with exponential moving average momentum, the two algorithms being equivalent (Proposition 3).

## Limits

- The convergence is stated for a non-convex stochastic objective and measures the gradient residual at a randomly chosen iterate; it says nothing about the direction the iterates converge to.
- The bound of Theorem 4 holds for a sequence generated with parameters obeying restrictions (R1)-(R3), which limit how the second-moment parameter and the base learning rate may decay; the theorem is not a claim about every default setting of Adam.
- The counterexamples of [[reddi2018convergence]] use convex functions; the paper's own analysis needs the non-convex assumptions (A1)-(A4).