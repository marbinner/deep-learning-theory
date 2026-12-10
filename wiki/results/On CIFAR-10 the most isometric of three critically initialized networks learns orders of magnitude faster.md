---
type: result
summary: On CIFAR-10, among three critically initialized networks of depth 200 and width 400, the most isometric one, orthogonal tanh with small pre-activation variance, learns orders of magnitude faster than the least isometric, a ReLU network.
rigor: empirical
provenance: published
source: "[[pennington2017resurrecting]]"
locator: "Section 3, Figures 4 and 5"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent (definition)]]", "[[Stochastic gradient descent with momentum]]", "[[Adam]]", "[[Critical initialization with unit mean squared Jacobian factor]]"]
unreported: [objective, regime]
uses: ["[[Input-output Jacobian]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Vanishing and exploding gradients]]"]
review: draft
---

Train fully connected networks of depth $L = 200$ and width $m = 400$ on [[CIFAR-10]] with [[Stochastic gradient descent (definition)|SGD]], [[Stochastic gradient descent with momentum|momentum]], RMSProp or [[Adam]], each at a critical initialization with $\chi = 1$, so that all three classes have mean squared singular value one and neither vanish nor explode their gradients on average. The three classes are: tanh with small weight variance $\sigma_w^2 = 1.05$; tanh with large weight variance $\sigma_w^2 = 2$; and ReLU with $\sigma_w^2 = 2$. Measuring the learning time as the number of steps to reach a threshold test accuracy, the most isometric network, orthogonal tanh with small $\sigma_w^2$, learns several orders of magnitude faster than the least isometric one, the ReLU networks, and the relative ordering of the learning curves persists across all four optimizers. The learning speed is strongly correlated with the largest singular value $s_{\max}$ of the [[Input-output Jacobian|input-output Jacobian]] at initialization: networks with $s_{\max}$ closer to $1$ learn faster. For the orthogonal tanh networks at fixed small pre-activation variance, the optimal learning time grows as $O(\sqrt{L})$ in the depth and the optimal learning rate scales as $O(1/L)$.

```quote
The relative ordering of curves robustly persists across optimizers, and is strongly correlated with the degree to which dynamical isometry is present at initialization, as measured by $s_{\text{max}}$ in Fig. 3. Networks with $s_{\text{max}}$ closer to $1$ learn faster, even though all networks are initialized critically with $\chi=1$. The most isometric orthogonal $tanh$ with small $\sigma_{w}^{2}$ trains several orders of magnitude faster than the least isometric ReLU network. [...] Furthermore, the extent of dynamical isometry at initialization strongly predicts the speed of learning. The effect is large, with the most isometric case (orthogonal $tanh$ with small $\sigma_{w}^{2}$) learning faster than the least isometric case (ReLU networks) by several orders of magnitude. [...] Moreover, these conclusions robustly persist across all optimizers.
```

> [!notation]
> - $s_{\max}$ — the largest singular value of the [[Input-output Jacobian|input-output Jacobian]] $J$.
> - $\chi$ — the mean of the squared singular values of one layer's Jacobian factor in a random deep network at large width; the mean squared singular value of the whole input-output Jacobian is $\chi^L$.

## Method

The source trains for $10^5$ steps with batch size $10^3$ and averages over 30 instantiations of each network. For each nonlinearity, initialization and optimizer it finds the optimal learning rate by grid search: for SGD and SGD with momentum, logarithmically spaced rates between $10^{-4}$ and $10^{-1}$ in steps of $10^{0.1}$; for Adam and RMSProp, the range $[10^{-7}, 10^{-4}]$ at the same step size. The learning time is the first step at which the test accuracy exceeds a threshold; the source says its qualitative conclusions are fairly independent of the threshold. The dataset is the standard CIFAR-10 with random flips and crops and random saturation, brightness and contrast perturbations.

## Remarks

- This is an experiment, not a theorem: it shows that the learning speed is correlated with dynamical isometry at initialization on these networks and this dataset, not that isometry causes faster learning in general.
- The source's prediction that the orthogonal-over-Gaussian advantage is significant only for tanh with small $\sigma_w^2$ and negligible for the other two classes is verified in Figure 4: the blue solid and dashed curves are well separated, compared to the red and black cases.
- The source measures the learning time at the level of individual networks; it does not report variance across the 30 instantiations beyond the averaging it does.
- The $O(\sqrt{L})$ learning time and $O(1/L)$ optimal learning rate are measured for orthogonal tanh networks by SGD (Figure 5), at fixed small pre-activation variance across depths, and the source describes the collapse onto a single curve as intriguing rather than derived.