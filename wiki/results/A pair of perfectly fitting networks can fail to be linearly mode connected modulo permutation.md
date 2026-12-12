---
type: result
summary: There are two two-hidden-layer ReLU networks that both fit the quadrant classification task perfectly and such that no permutation of their hidden units makes the straight line between them a path of correct predictions.
rigor: proved
kind: proposition
provenance: published
source: "[[ainsworth2023git]]"
locator: "Section 4 and Appendix A.6"
assumes: ["[[Quadrant classification task]]"]
independent-of: [initialization, objective, algorithm, regime]
excludes: ["[[Linear mode connectivity modulo permutation]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

There are two networks with two hidden layers of two ReLU units each, both perfect on the [[Quadrant classification task]], such that for every permutation of the hidden units of the second network the straight line between the parameters of the first and the permuted parameters of the second contains a point at which the network misclassifies some input. The two networks are constructed by hand in Appendix A.6 of [[ainsworth2023git]]; one tests whether $x_2 > 0$ in its first layer and whether $x_1 < 0$ in its second, and the other tests them in the opposite order. Both compute the label of the quadrant, and no relabelling of the two units of either layer can make the two orders agree along an interpolation.

```quote
In this section we argue that common optimization algorithms, especially SGD and its relatives, are implicitly biased towards solutions admitting linear mode connectivity. In particular, we demonstrate – by way of a counterexample – that adversarial, non-SGD solutions exist in loss landscapes such that no permutation of units results in linear mode connectivity. We present this counterexample in complete detail in Section A.6. The existence of adversarial basins suggests that our ability to find LMC between independently trained models is thanks to inherent biases in optimization methods. We emphasize that this counterexample does not contradict Conjecture 1; rather, it illustrates the importance of the conjecture’s restriction to SGD solutions (Entezari et al., 2021).
```

## Proof

The construction is explicit in Appendix A.6. The task is the [[Quadrant classification task]], and both networks have two hidden layers of two ReLU units. Equations (4) and (5) of the source give the two parameter vectors, and the paper enumerates the four permutations of the two units of each layer and plots the prediction function of every linear interpolation. None of the four gives a path on which every input receives its correct label; Figure 6 of the source shows the prediction functions along all of them.

## Remarks

- The source states the counterexample as a counterexample to universal linear mode connectivity, and says explicitly that it does not contradict [[Most SGD solutions are linearly mode connected modulo permutation]] because that conjecture is restricted to SGD solutions.
- The paper's argument is about the prediction functions along the interpolation, not about a particular scalar loss. It says that no permutation results in linear mode connectivity, and exhibits the functions; a loss that is minimized by a perfect fit and increases when an input is misclassified then has a positive barrier, but the source does not name such a loss.
- The construction uses two hidden layers; a one-hidden-layer network of the same task can be permuted to fit the two orders, which is why the counterexample needs the second layer.
- The result does not say which solutions SGD reaches, and it does not characterize the pairs that fail. It shows only that the property is not a consequence of the architecture alone.
