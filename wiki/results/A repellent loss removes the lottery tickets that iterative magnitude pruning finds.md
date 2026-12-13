---
type: result
summary: With a loss that repels each pruning round's optimum from the previous ones, the network trained by iterative magnitude pruning no longer finds winning tickets, and its accuracy matches a random reinitialization of the kept weights.
rigor: empirical
provenance: published
source: "[[maene2022towards]]"
locator: "Section 3"
assumes: ["[[Iterative magnitude pruning]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
shows: ["[[Linear mode connectivity]]"]
about: ["[[Lottery ticket hypothesis]]"]
supports: ["[[SGD seeks out a well-initialized subnetwork]]"]
review: draft
---

When [[Iterative magnitude pruning]] on [[CIFAR-10]] with ResNet20 and Conv-4 is given an added loss that repels the optimum of every pruning round from the optima of the previous rounds, the procedure no longer finds a [[Winning ticket|winning ticket]]: the rewound subnetwork's test accuracy matches that of a random reinitialization of the kept weights, at every sparsity level. Removing the repulsion restores the tickets. The reinitialization experiment is unaffected by the repulsion, so the loss acts on the pruning procedure's ability to find the tickets, not on the trainability of the tickets it finds. The training is momentum [[Stochastic gradient descent with momentum|stochastic gradient descent]] at a batch size of 128; the repulsion is a squared cosine between the current parameters and the previous optima, with weight $\lambda_r = 2$ (Section 3, Appendix D).

```quote
The addition of the repellent loss removes the ability to find lottery tickets, and induces performance similar to that of the random reinitialization of regular IMP. [...] In contrast, the reinitalization performance is not noticeably affected.
```

## Method

- The source adds to the training loss a term proportional to the squared cosine between the current parameters and the parameters of the optima of the previous pruning rounds, with coefficient $\lambda_r = 2$ for repulsion and $\lambda_r = -1$ for attraction (Section 3, Appendix D), and compares the rewound ticket's test accuracy with a random reinitialization of the kept weights at sparsity levels from low to high (Figure 3). The runs are ResNet20 and Conv-4 on CIFAR-10 with momentum stochastic gradient descent at batch size 128 (Table 1); the training loss is not named in the paper, so `objective` is left unreported, and the pruning is [[Iterative magnitude pruning]].
- The source's symbol for the repulsion coefficient is `$\lambda_r$`; the wiki's `$\lambda$` is the weight-decay strength, so the two are kept apart here.

## Remarks

- Of [[SGD seeks out a well-initialized subnetwork]], the note is the sharpest measurement of what the conjecture's mechanism needs: the ticket wins only when the pruning procedure can lead the sparse network back to the region of the pruning solution, and a loss that pushes the training away from that region removes the ticket's advantage completely, matching a random reinitialization. The initialization is not what makes the ticket train when the procedure is repelled from the pruning solution, which is evidence against reading the conjecture's mechanism as sufficient; the source reads its own result as "strong credence" for the interpretation that lottery tickets retrain to the same regions as the pruning solution (Section 6).
- The repellent loss changes the objective, so the note measures the conjecture's mechanism under a condition on the `objective` axis that the source does not report for the attractive setting; `unreported` would name it, but the axis the source restricts is the one the statement is about.
- The note does not say which property of the pruning solution the ticket needs to retrain to: [[Lottery tickets retrain to the region of the pruning solution]] measures the ticket's closeness to the pruning solution in distance and in function space, and this note measures what happens when the training is pushed away from it.