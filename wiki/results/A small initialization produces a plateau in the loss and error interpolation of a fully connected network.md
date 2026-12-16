---
type: result
summary: A deep fully connected network with small initialized weights, bounded trained weights and a gap between output biases has an error and loss plateau along the linear interpolation.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2023plateau]]"
locator: "Theorem 1, Section 3"
assumes: ["[[Fully connected network with identity or rectified linear activation and a last-layer bias]]", "[[Balanced k-class dataset with inputs of norm at most one]]", "[[Small weight initialization and bounded trained weights]]", "[[All biases are initialized to zero]]", "[[Last-layer biases have a gap after training]]", "[[Cross-entropy loss]]"]
independent-of: [algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Monotonic linear interpolation]]"]
review: draft
---

Let $g$ be the [[Fully connected network with identity or rectified linear activation and a last-layer bias|fully connected network]] of [[wang2023plateau]], Section 3, with depth $L \ge 3$, identity or ReLU activation, output width $k$, and output-layer bias initialized to zero. Let the training set be a [[Balanced k-class dataset with inputs of norm at most one|balanced k-class dataset with inputs of norm at most one]], let the weights satisfy [[Small weight initialization and bounded trained weights|norm bounds delta at initialization and V_max after training]], and suppose the trained output-layer biases have a [[Last-layer biases have a gap after training|gap]] with

$$\gamma_{\min} = b^{(L)}_{T,j^\star} - \max_{j \ne j^\star} b^{(L)}_{T,j}, \qquad \gamma_{\max} = b^{(L)}_{T,j^\star} - \min_{j \ne j^\star} b^{(L)}_{T,j}.$$

For every $\varepsilon > 0$, if

$$\delta < \min\!\left( \frac{\varepsilon^{1/L}}{L},\, \frac{1}{L^2},\, \left(\frac{1}{2\mathrm{e}}\right)^{\frac{2}{L-2}} \right),$$

then with

$$\alpha_1 = \frac{\delta}{\gamma_{\min}}, \qquad \alpha_2 = \left(\frac{1}{1+\sqrt{\delta}}\right)^{\frac{L}{L-1}} \left(\frac{\gamma_{\min}}{2 V_{\max}^L}\right)^{\frac{1}{L-1}}, \qquad \alpha_3 = \frac{\varepsilon^{1/L}}{V_{\max}},$$

the [[Cross-entropy loss|average cross-entropy loss]] $\mathcal{L}(\theta_\alpha)$ and training error along the interpolation satisfy:

1. for every $\alpha \in [\alpha_1,\alpha_2]$, the training error equals $1 - 1/k$;
2. for every $\alpha \in [0,\alpha_3]$,

$$\log k - 2\mathrm{e}\varepsilon \le \mathcal{L}(\theta_\alpha) \le \log k + \alpha \gamma_{\max} + 2\mathrm{e}\varepsilon .$$

```quote
Suppose the network is defined as in Equation (1) and suppose the weights satisfy $\left\|V^{(0)}_{i}\right\|\leq\delta,\left\|V^{(T)}_{i}\right\|\leq V_{\max}\ $ for all layers $i\in[r].$ On a $k$-class balanced dataset whose inputs have $\ell_{2}$ norm at most $1$, if Assumption 1 holds, for any $\epsilon>0,$ as long as $\delta<\min\left(\frac{\epsilon^{1/r}}{r},\frac{1}{r^{2}},\left(\frac{1}{2e}\right)^{\frac{2}{r-2}}\right)$, there exist $\alpha_{1}=\frac{\delta}{\gamma_{\min}},\alpha_{2}=\left(\frac{1}{1+\sqrt{\delta}}\right)^{\frac{r}{r-1}}\left(\frac{\gamma_{\min}}{2V_{\max}^{r}}\right)^{\frac{1}{r-1}}$ and $\alpha_{3}=\frac{\epsilon^{1/r}}{V_{\max}}$ such that

- 1.

for all $\alpha\in[\alpha_{1},\alpha_{2}],$ the error is $1-1/k$;

- 2.

for all $\alpha\in[0,\alpha_{3}],$ we have
$\log k-2e\epsilon\leq\frac{1}{N}L\left(\left\{V^{[\alpha]}_{i}\right\},b^{[\alpha]}\right)\leq\log k+\alpha\gamma_{\max}+2e\epsilon,$
where $N$ is the number of training examples.
```

> [!notation]
> - $g$ — the network output.
> - $\gamma$ — the gap between the largest trained output bias and the other trained output biases; $\gamma_{\min}$ and $\gamma_{\max}$ are its smallest and largest values.
> - $\varepsilon$ — the approximation parameter in the loss bound.
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.
> - $\alpha_1, \alpha_2, \alpha_3$ — the endpoints and loss scales of the plateau intervals.
> - $j^\star$ — the class with the largest trained output bias; the source writes it `i^{*}`.

## Proof

The proof is in Appendix B.3 of [[wang2023plateau]]. The output of the interpolated network can be written as $\alpha^L$ times the weight signal plus $\alpha$ times the bias, so for small $\alpha$ the bias term with magnitude $\alpha$ dominates the weight signal of order $\alpha^L$ while the signal is below the bias gap. Consequently all examples are classified into the class with the largest bias over the interval $[\alpha_1,\alpha_2]$, which gives error $1-1/k$, and the average cross-entropy is bounded by the softmax of the bias vector up to the signal contribution, giving the loss plateau on $[0,\alpha_3]$.

## Remarks

- The source emphasizes that the plateau does not imply that optimization is difficult: its theory says the length depends on the initialization scale, depth and bias gap rather than on the optimization landscape's obstacles (Section 1.1 and Section 6).
- The bias gap is essential for the error plateau; if all biases are equal, the interpolated network predicts the trained labels whenever the weight signal dominates (Section 3).
- The theorem's assumptions of a small initialization and a bias gap are made explicit; [[Bias initialization scale and depth control the plateau in the interpolation of trained networks]] reports the corresponding effects in experiments where the source also observes plateaus with standard initialization on CIFAR-100.
