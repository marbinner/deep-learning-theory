---
type: assumption
summary: Each task after the first is fitted by minimizing its own squared error plus a penalty proportional to the squared change of the parameters from their values before the task.
axis: objective
source: "[[shan2024order]]"
locator: "Eq. (2), Section 2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The tasks arrive in the order $1,\dots,T$. Learning the first task minimizes only the squared error on its data. Each task $t\ge 2$ is fitted by selecting the weights $\theta_t$ according to the cost

$$E_t(\theta_{t}\mid \theta_{t-1})=\frac{1}{2}\sum_{i=1}^{n}\bigl(f(x_{t,i};\theta_{t})-y_{t,i}\bigr)^{2}+\frac{1}{2}\beta^{-1}\sigma^{-2}\lVert\theta_{t}\rVert^{2}+\frac{1}{2}\beta^{-1}\lambda\lVert\theta_{t}-\theta_{t-1}\rVert^{2},$$

where $T$ is the number of tasks, $n$ the number of examples of one task, $f$ the network's prediction function, and $\beta>0$ the inverse temperature controlling how well the model interpolates its data. The source's $\sigma^{-2}>0$ and $\lambda\ge 0$ scale the norm penalty on the weights and the penalty on the change of the weights from the previous task; the cost of task $1$ has the same form without the change penalty. The condition restricts only the objective: how large the two penalties are is free.

```quote
The first term measures the error of $f_{t}$ on $D_{t}$. The second term acts as regularization that favors weights with small norm, which is known to encourage good generalization [28]. The third term is a perturbation penalty that favors small weight changes relative to $\Theta_{t-1}$, a natural strategy for mitigating forgetting [11, 10, 6, 29]. $\beta>0$ denotes the inverse temperature, controlling how well $f_{t}$ interpolates $D_{t}$. $\sigma^{-2}>0$ and $\lambda\geq 0$ respectively scale the $L_{2}$ regularization and the perturbation penalty. The cost function for learning $D_{1}$, $E\left(\Theta_{1}|D_{1}\right)$, has the same form but without the penalty.
```

> [!notation]
> - $T$ — the number of tasks in the sequence.
> - $E_t$ — the cost of task $t$ that the Gibbs formulation of [[shan2024order]] samples from; the source writes the task data and the weights in its own symbols.
> - $\beta$ — the inverse temperature of the Gibbs formulation, controlling how well the model interpolates its data.

## Remarks

- The source writes the weights, the prediction, the task data and the inputs and labels in its own symbols; this note writes them $\theta_t$, $f$ and $x_{t,i}, y_{t,i}$ in the wiki's symbols, and the quote keeps the source's.
- The source's Gibbs formulation reads the cost as the energy of a Boltzmann distribution: learning task $t$ samples weights from this cost, and the weight-change penalty is what makes the samples of consecutive tasks close to each other when the penalty grows (Section 2, Figure 1b).
- The penalty on the weight change is what distinguishes this condition from [[No weight regularization]]; it is uniform across weights, unlike the importance-weighted penalties of regularization-based continual learning methods, which the source names as a future direction (Section 5).
- The source discusses the limit where the weight-change penalty tends to infinity for its simplified analysis, in which the hidden-layer weights never change from their initialization (Section 3.1); the condition itself allows any finite penalty strength, and the source's finite-penalty statements hold for finite strength (Section 4.4).
