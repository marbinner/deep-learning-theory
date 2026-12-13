---
type: result
summary: On MNIST/LeNet5 and ImageNet/ResNet-50, a lottery ticket's initialization starts closer to the pruning solution than a random initialization does, and the trained ticket stays in the pruning solution's basin.
rigor: empirical
provenance: published
source: "[[evci2022gradient]]"
locator: "Section 4.3, Table 3"
assumes: ["[[Stochastic gradient descent with momentum]]"]
uses: ["[[Basin of attraction]]"]
unreported: [target]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Error barrier]]"]
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

In a 95% sparse [[Convolutional networks|convolutional network]] on [[MNIST]] (LeNet5, ReLU) and in an 80% sparse ResNet-50 on ImageNet-2012, trained by [[Stochastic gradient descent with momentum|momentum stochastic gradient descent]], a [[Lottery ticket hypothesis|lottery ticket]] found by [[Iterative magnitude pruning]] starts closer to the pruning solution than a random initialization does, and retrains to the region of that solution. Five models trained from lottery-ticket initializations with different seeds end, on average, more than three times closer to the pruning solution (average $L^2$ distance `d_{final}` = 8.03 against 25.64) than five trained from random initializations do, and on ResNet-50 five times closer (39.35 against 215.98). The linear path from each trained lottery-ticket solution to the pruning solution shows no loss barrier, the path from a random initialization's solution does, so the trained lottery-ticket solutions sit in the same [[Basin of attraction|basin]] as the pruning solution. The average fraction of class predictions on which the lottery-ticket models disagree with the pruning solution is $0.0043$, against $0.0316$ for random initializations, and an ensemble of the lottery-ticket models gains $0.06\%$ on MNIST and $0.54\%$ on ImageNet-2012, where a random sparse initialization gains $0.96\%$ and $2.89\%$.

```quote
In Figs. 5(c) and 5(f) we look at the linear paths between pruning solution and 4 other points: LT initialization/solution and random (scratch) initialization/solution. [...] The path from the scratch solution depicts a loss barrier; [...] In contrast, LTs are linearly connected to the pruning solution in both small and large-scale experiments indicating that LTs have the same basin of attraction as the pruning solutions they are derived from.
```

## Method

- The source trains five models from lottery-ticket initializations and five from random initializations with the same pruning mask, with different seeds, and measures the average $L^2$ distance to the pruning solution at initialization and after training (Figure 5), the loss along the linear paths between the solutions (Figure 5), and the disagreement of the models' predictions with the pruning solution's (Table 3, Appendix F). The runs are LeNet5 on MNIST at 95% sparsity and ResNet-50 on ImageNet-2012 at 80% sparsity, trained by momentum stochastic gradient descent (Appendix A, Table 4: batch size 128 and 4096, learning rate 0.05 with a cosine schedule and 1.6 with a step schedule, momentum 0.9); the training loss is not named in the paper, so `objective` is left unreported, and the lottery-ticket initializations are the ones [[Iterative magnitude pruning]] finds.
- The source gives the distances as `d_{init}` and `d_{final}`, the $L^2$ distance to the pruning solution at initialization and after training, in the notation of the paper.

## Remarks

- Of [[SGD seeks out a well-initialized subnetwork]], the note bears on the mechanism the conjecture proposes, that the initial weights of the sparse subnetwork explain its trainability: the ticket's initial weights are not a good initialization in themselves, since the source shows that they do not improve the gradient flow at initialization or early in training (Section 4.3); the initialization is close to the pruning solution the ticket is derived from, and the trained ticket stays in that solution's basin and learns nearly the same function. The source itself draws this consequence: "the results presented in this paper suggest this success may be due to the underlying pruning algorithm (and transfer learning) rather than LT initializations themselves" (Section 4.3, Implications (d)). The measurements support the conjecture's mechanism while pointing at the pruning procedure, not the initialization, as its cause, so they bear on the conjecture without proving or refuting it.
- The note says nothing about a winning ticket that is not derived from a pruning solution, and [[Winning tickets lose their advantage when reinitialized]] and [[A repellent loss removes the lottery tickets that iterative magnitude pruning finds]] measure the same dependence from the other side: perturb the initialization away from the pruning solution and the ticket stops winning.
- The linear-path measurements give a barrier only for the scratch solution at low and medium sparsity; [[Winning tickets are found from initialization when the batch size is large]] measures barriers between successive pruning rounds and finds them at every sparsity except medium, where the basins are not the same at every round. The two measurements answer different questions, paths from a fixed starting point and paths between rounds, and do not contradict each other.
- The source measures the basin with linear paths only and notes that nonlinear low-energy paths may exist between two solutions that look separated (Section 4.3, footnote); the function similarity is measured by disagreement with the pruning solution's predictions, not by a property of the learned function.