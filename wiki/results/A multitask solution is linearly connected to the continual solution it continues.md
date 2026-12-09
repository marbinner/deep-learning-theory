---
type: result
summary: On rotated MNIST and split CIFAR-100, a multitask solution trained from the same initialization as the continual one is joined to the continual minima by a straight line of low loss; a different initialization breaks it.
rigor: empirical
provenance: published
source: "[[mirzadeh2020linear]]"
locator: "Sections 2.1 and 3, and Appendix B; Section 4 and Appendix D.3 for the algorithm"
about: ["[[Linear mode connectivity]]"]
uses: ["[[Error barrier]]", "[[Linear mode connectivity (definition)]]", "[[CIFAR-100]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
assumes: ["[[CIFAR-100]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

[[mirzadeh2020linear]] study two solutions of the same two-task objective: the continual one $\hat{\theta}_2$, found by learning task 1 and then task 2 in sequence, and the multitask one $\theta^\star_2$, found by continuing from $\hat{\theta}^\star_1$ (the solution of task 1) and training on the two tasks together. They report the following, on rotated MNIST with a two-layer MLP and on split CIFAR-100 with a ResNet-18:

- The validation loss along the line segment between $\hat{\theta}^\star_1$ and $\theta^\star_2$ stays low, and likewise between $\hat{\theta}_2$ and $\theta^\star_2$: the multitask minimum is linearly mode connected to the continual minima when both start from the same initialization.
- The loss along the segment between the continual solution $\hat{\theta}^\star_1$ and the continual solution $\hat{\theta}_2$ increases: the two continual minima are not connected by the same low-loss line.
- When the multitask minimum is trained from a different initialization instead of from $\hat{\theta}^\star_1$, the linear connectivity breaks and the segment is separated by a wall (split CIFAR-100, Figure 8 of the source).
- The connectivity also breaks when the structure shared between the tasks is destroyed: independent Gaussian noise added to the inputs of task 2, random corruption of a fraction of the labels of task 2, or removal of classes from the multitask training set each disconnect the two solutions more as the corruption grows, in a two-task MNIST→Fashion-MNIST setup (Appendix B.2 of the source).

The paper proposes Mode Connectivity SGD, which constrains the continual minimum to have a low-loss path to the minima of the previous tasks by minimizing the average loss along the segments to them, and reports that it outperforms five continual learning methods on 20-task permuted MNIST, rotated MNIST and split CIFAR-100, and on permuted MNIST with the number of tasks grown to 50 (Section 4 and Appendix D.3 of the source).

```quote
To demonstrate linear connectivity holds for subsequent MTL and CL minima, we plot the validation loss on the line-segment interpolating between all subsequent minima for both task 1 and 2 on Rotated MNIST and CIFAR in Fig. 4. The low loss interpolation to $w^{*}$’s indicates that indeed along this linear path, the loss stays low. [...] As illustrated, the multitask minima is no longer linearly connected to $\hat{w}_{1}$ and is separated by a wall. The same phenomenon holds for the next minima, and in Fig. 8(c), we show this for $\hat{w}_{2}$.
```

## Method

The barrier is measured as the validation loss evaluated on the line segment between two minima, for minima found over five tasks in sequence on rotated MNIST and on split CIFAR-100; the architectures are a two-layer MLP of 100 ReLU units on MNIST and a ResNet-18 with three times fewer feature maps on CIFAR-100 (Appendix C.2 of the source). Results are averaged over five runs with different random seeds.

## Remarks

- The result is empirical, and the setting is a continual learning one: the two endpoints are the solution of a first task and a solution of two tasks trained together, not two independent runs of one training.
- The paper's explanation, that the multitask updates move in directions of low curvature of the first task's loss, is an argument supported by Hessian eigenvector overlaps in one benchmark (Section 3 of the source), not a theorem.
- The source does not state an architecture-independent condition for linear mode connectivity between the continual and the multitask solutions; it reports which of its interventions break the connectivity. `data` and `target` name only the benchmarks tried.
