---
type: result
summary: Against the two networks that Madry et al. trained against projected gradient descent, Auto-PGD and the AutoAttack ensemble lower robust accuracy by under one point below projected gradient descent run with restarts and a tuned step.
rigor: empirical
provenance: published
source: "[[croce2020reliable]]"
locator: "Section 6, Table 2; Appendix C.1, Table 9"
assumes: ["[[Inputs in the unit box]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]"]
unreported: [target, initialization, objective, regime]
supports: ["[[No first-order adversary beats projected gradient descent]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

[[croce2020reliable]] attack the two networks that [[madry2019towards]] trained by [[Adversarial training|adversarial training]] against the [[Projected gradient descent adversary|projected gradient descent adversary]]. One is on MNIST with $\ell_\infty$ radius $0.3$, and one is a WideResNet-34-10 on CIFAR-10 with $\ell_\infty$ radius $8/255$. Robust accuracy, in per cent of the test set:

| | listed by the source as reported | projected gradient descent, best of six versions | Auto-PGD | AutoAttack | Square, without gradients |
|---|---|---|---|---|---|
| CIFAR-10 | 47.04 | 44.81 | 44.56 | 44.04 | 53.10 |
| MNIST | 89.62 | 90.29 | 89.40 | 88.50 | 88.56 |

- Projected gradient descent and Auto-PGD both maximize the cross-entropy loss, with the same budget of 100 iterations and 5 random restarts. The six versions of projected gradient descent are three fixed step sizes, $\varepsilon/10$, $\varepsilon/4$ and $2\varepsilon$, each with and without momentum.
- AutoAttack takes, for each test point, the best of four attacks: Auto-PGD on the cross-entropy loss, targeted Auto-PGD on the difference of logits ratio loss, the targeted FAB attack, and the Square attack, which uses no gradients.

On these two networks, Auto-PGD lowers robust accuracy below the best projected gradient descent at the same budget by $0.25$ points on CIFAR-10 and $0.89$ points on MNIST. Both maximize the cross-entropy loss and use only the gradient of the loss with respect to the input. On CIFAR-10, the strongest single attack of the ensemble is targeted Auto-PGD on the difference of logits ratio loss, at $44.28$. It and the whole ensemble lie $0.53$ and $0.77$ points below the best projected gradient descent. On MNIST the largest single gain comes from Square, which is not a first-order attack.

> [!notation]
> - $\varepsilon$ — the radius of the $\ell_\infty$ ball of allowed perturbations.

```quote
We see that APGD achieves with all losses the lowest (lower is better) robust accuracy in most of the cases (36 out of 49 with CE loss, 42/49 with CW loss, 39/49 with the DLR loss). Moreover, while on average PGD with Momentum and step size $\epsilon/4$ is slightly better than the other versions of PGD, the best version of PGD varies with the classifier, and in particular there is large variance among the results obtained by different step sizes.
```

## Remarks

- **What the numbers bear on.** The conjecture is that no first-order adversary finds significantly better local maxima of the loss than projected gradient descent. This result measures robust accuracy, the fraction of test points on which no attack finds a misclassified perturbation, not the value of the loss at the maxima. On the networks that the conjecture was made for, the differences between first-order attacks run with comparable care are below one point.
- **The reported numbers.** The source evaluates the networks that the authors made available, with clean accuracy $98.53$ and $87.14$. Its column of reported robust accuracy gives $89.62$ and $47.04$. [[madry2019towards]] itself reports $89.3$ per cent on MNIST against projected gradient descent with 100 steps and 20 restarts (its Table 1), and $45.8$ per cent on CIFAR-10 against 20 steps (its table for CIFAR10). AutoAttack is $0.8$ and $1.76$ points below the paper's numbers, and $1.12$ and $3.00$ below the source's. Most of the CIFAR-10 gap is closed by projected gradient descent alone, with restarts and a tuned step. So the gap measures the strength of the earlier evaluations more than an advantage of the newer attacks.
- **Other networks in the same tables.** Rows 4 and 6 of the CIFAR-10 part of Table 2 tell a less tidy story. On the cross-entropy loss, Auto-PGD is again within $0.35$ points of the best projected gradient descent (Table 9: $56.76$ against $56.78$, and $51.52$ against $51.85$). But targeted Auto-PGD on the difference of logits ratio loss lowers robust accuracy further, to $53.43$ and $49.32$: $3.35$ and $2.53$ points below the best projected gradient descent on the cross-entropy loss. So a first-order attack on another loss, aimed at one wrong class at a time, can find misclassifications that projected gradient descent on the cross-entropy loss misses. Read literally, the conjecture is about the maxima of the loss under attack, and on that loss the attacks agree. For its practical reading, robustness against every first-order attack, these rows are evidence of a gap of a few points.
- **Evaluations in general.** Over all 49 deterministic defenses, the robust accuracy that AutoAttack finds is lower than the reported one in all but one case, by more than 10 points in 13. The source names, as frequent pitfalls of evaluations, attack parameters that were not tuned and gradient obfuscation or masking.
- **What would contradict the conjecture.** A first-order attack on the same loss that found clearly higher maxima than projected gradient descent with restarts and a tuned step, on a network trained against it. This source does not find one.
