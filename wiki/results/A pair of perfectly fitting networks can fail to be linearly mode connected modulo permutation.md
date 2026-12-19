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
about: ["[[Connectivity on unseen data]]"]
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
- The construction uses two hidden layers of two units, and the two networks differ in the order in which the layers test the two inputs: one tests whether $x_2 > 0$ before $x_1 < 0$ and the other the reverse. The source makes no claim about what a one-hidden-layer network of the task could do.
- The source states the result as the demonstration that linear mode connectivity is an emergent property of training procedures, not of model architectures, leaves the pairs that fail uncharacterized ("adversarial, non-SGD solutions exist", and "the precise connection between optimization algorithms and linear mode connectivity remains unclear"), and says nothing about which solutions SGD reaches.
- On [[Connectivity on unseen data]]: the source connects the pair to the bias of optimization methods — adversarial basins exist (Section 4), and LMC "is an emergent property of training procedures, not of model architectures" — and to nothing about risk on unseen data. On this page's reading, the pair bears on the question by ruling out the reading that a pair of classifiers with low training loss is joined by a path that stays low on unseen data: both networks are perfect on the task's data (line 1653), and no permutation of the units makes the segment a path without misclassified inputs (line 1675); the step from these two to the training loss at the endpoints is this remark's own inference, as the source names no loss in Appendix A.6. The pair is not the open problem's counterexample: the two networks are hand-constructed rather than trained, no loss is named for the barrier, and the open problem asks for two *trained* classifiers of small population risk along whose low-training-loss path the population risk rises by an amount that does not vanish — which this pair is not.
