---
type: paper
title: "Preconditioning for Physics-Informed Neural Networks"
authors: [Songming Liu, Chang Su, Jiachen Yao, Zhongkai Hao, Hang Su, Youjia Wu, Jun Zhu]
year: 2024
venue: "arXiv preprint arXiv:2402.00531"
arxiv: "2402.00531"
summary: "Proposes the condition number of the training problem as a diagnostic of the pathologies of PINN training, proves theorems relating it to error control and convergence, and gives an algorithm that preconditioners the loss terms."
review: draft
---

## What it shows

- The paper proves theorems that relate the condition number of the PINN training problem to the control of the error and to the convergence of gradient descent on it, in the setting the source states.
- It presents a preconditioning algorithm that rebalances the loss terms and reports, on 18 PDE problems, that it reduces the error by about an order of magnitude in 7 of them.

## Limits

- The theorems are stated under the conditions the source assumes (over-parameterization, the limits it names); the paper itself does not claim a result for finite networks at practical learning rates beyond the experiments.
- The experiments are on the problems the source chooses, and its errors are measured against reference solutions computed by other methods.