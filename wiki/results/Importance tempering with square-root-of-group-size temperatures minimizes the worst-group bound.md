---
type: result
summary: "For two-layer 2-homogeneous networks, the worst-group classification error is bounded by max_i f[i] sqrt(C(F)/n_j) with high probability when the temperatures sum to a constant, and f[i] proportional to sqrt(n_i) minimizes the bound."
rigor: proved
kind: theorem
provenance: published
source: "[[lu2022importance]]"
locator: "Theorem 2"
assumes: ["[[Homogeneous model trained by gradient flow below the loss threshold]]", "[[Importance tempering]]", "[[Groups are the classes under label shift]]"]
independent-of: [initialization]
models: []
architectures: []
shows: []
quantity: ["[[Worst-group risk]]"]
review: draft
---

Let $\mathcal{F}$ be the function class of two-layer 2-homogeneous neural networks and $\mathcal{C}(\mathcal{F})$ a proper complexity measure of it, and let the data come from $N_i$ points of class $i$ drawn from $\varpi_i$ — the label shift setting, the groups of [[Groups are the classes under label shift]], the classes. If the temperatures sum to a constant, then with high probability over the training data the worst-group classification error of the trained network satisfies

$$\max_i \mathbb{P}_{x \sim \varpi_i}\bigl[ y_i\, q(x, \theta) \le 0 \bigr] \;\lesssim\; \max_i \vartheta_i \sqrt{\frac{\mathcal{C}(\mathcal{F})}{N_j}},$$

and choosing the temperatures proportional to the square root of the group sizes, $\vartheta_i \propto \sqrt{N_i}$, minimizes the bound ([[lu2022importance]], Theorem 2). The bound trades the largest temperature against the group whose size enters the denominator, which the source writes $n_j$ without saying which group $j$ is. Remark 2 of the source gives the same optimizer for the bound on the average error under a balanced test distribution.

```quote
Let $\mathcal{F}$ denote the function class of two-layer 2-homogeneous neural networks, and let $\mathcal{C}(\mathcal{F})$ denote some proper complexity measure of the model class. If we fix the sum of temperatures $\sum_{i}f[i]$ to be a constant, then with high probability over the randomness of the training data, we have $$\max_{i}\mathbb{P}_{x\sim p_{i}}\left[y_{i}q(x,\theta)\leq 0\right]\lesssim\max_{i}{f[i]}\sqrt{\frac{\mathcal{C}(\mathcal{F})}{n_{j}}}.$$ Furthermore, selecting $f[i]\propto{\sqrt{n_{i}}}$ minimizes the resulting bound.
```

> [!notation]
> - $q$ — the output of the network on an input, the source's letter, as declared in [[Importance tempering]].
> - $\mathcal{C}(\mathcal{F})$ — the complexity measure of the function class $\mathcal{F}$ that the bound is stated in; the source leaves it as "some proper complexity measure".
> - $N_i$, $\varpi_i$ — the number of training points and the distribution of class $i$; in the label shift setting the classes are the groups; the source writes the distribution `p_i`.
> - $\vartheta_i$ — the temperature of group $i$, as in [[Importance tempering]]; the source writes it `f[i]`.
> - $C$ — the model capacity constant of the group-adjustment heuristic of [[sagawa2020distributionally]], Equation 5, as declared in its paper note.

## Remarks

- The bound is a high-probability bound on the population error of the trained network, not a bound on the empirical loss; the source proves it in its Appendix B by combining the margin theorem with a covering argument over the function class.
- The exponent $1/2$ on $N_j$ is what the square-root temperatures match: with $\vartheta_i \propto \sqrt{N_i}$ the bound scales as the square root of the complexity over the group whose size enters the denominator. The group adjustments of [[Group adjustments to the worst-group risk cut the error on the smallest groups]] add a $C/\sqrt{n_g}$ term to each group's empirical risk as a heuristic ([[sagawa2020distributionally]], Equation 5); whether the two $1/\sqrt{n}$ scalings are "the same" is an observation of this page, not of either source.
- The source tests the prediction on CIFAR-10 and Fashion MNIST with a ResNet-32, sweeping the minority temperature as a power of the imbalance ratio and finding the best performance at the exponent $0.5$, square-root temperatures (Section 3.1).