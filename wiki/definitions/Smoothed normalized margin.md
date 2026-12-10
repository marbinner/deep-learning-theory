---
type: definition
kind: quantity
summary: The smallest training margin divided by the L-th power of the parameter norm, with the smallest margin replaced by a smooth function of the training loss.
source: "[[lyu2020gradient]]"
locator: "Eq. (2) and Eq. (3)"
uses: ["[[Maximum-margin problem for homogeneous networks]]"]
review: draft
---

Let $\Phi$ be a [[homogeneous network]] of order $L$ with parameters $\theta$, trained on data $(x_i, y_i)$ with $y_i \in \{-1, 1\}$. The margin of example $i$ is $q_i(\theta) = y_i \Phi(\theta; x_i)$ and the smallest margin is $q_{\min}(\theta) = \min_i q_i(\theta)$. The **normalized margin** is the smallest margin divided by the $L$-th power of the parameter norm,

$$\bar\gamma(\theta) = \frac{q_{\min}(\theta)}{\lVert \theta \rVert^L} ,$$

which is what the margin of the normalized parameters $q_{\min}(\theta / \lVert \theta \rVert)$ is called. Because the smallest margin is not differentiable where two examples tie for it, the source replaces it by a smooth function of the training loss: the **smoothed normalized margin** is

$$\tilde\gamma(\theta) = \frac{\log \frac{1}{\mathcal{L}(\theta)}}{\lVert \theta \rVert^L}$$

for the [[exponential loss]], and for a loss $\ell$ whose inverse $\ell^{-1}$ exists,

$$\tilde\gamma(\theta) = \frac{\ell^{-1}(\mathcal{L}(\theta))}{\lVert \theta \rVert^L} .$$

The smoothing is a small correction at every point:

$$\bar\gamma(\theta) - \lVert \theta \rVert^{-L} \log N \le \tilde\gamma(\theta) \le \bar\gamma(\theta),$$

where $N$ is the number of training examples; along a sequence on which the training loss falls to zero it follows that $|\bar\gamma(\theta) - \tilde\gamma(\theta)| \to 0$.

> [!notation]
> - $\bar\gamma$ — the normalized margin: the smallest margin over the training set divided by $\lVert \theta \rVert^L$.
> - $\tilde\gamma$ — the smoothed normalized margin, with the smallest margin replaced by a smooth function of the training loss.
> - $\mathrm{LSE}$ — the LogSumExp function: the logarithm of the sum of the exponentials of its arguments.
> - $N$ — the number of training examples.

```quote
The margin for a single data point $({\bm{x}}_{n},y_{n})$ is defined to be $q_{n}({\bm{\theta}}):=y_{n}\Phi({\bm{\theta}};{\bm{x}}_{n})$, and the margin for the entire dataset is defined to be $q_{\min}({\bm{\theta}}):=\min_{n\in[N]}q_{n}({\bm{\theta}})$. [...] By homogenity, the margin $q_{\min}({\bm{\theta}})$ scales linearly with $\|{\bm{\theta}}\|_{2}^{L}$ for any fixed direction since $q_{\min}(c{\bm{\theta}})=c^{L}q_{\min}({\bm{\theta}})$. So we consider the normalized margin defined as below: [...] For a loss function $\ell(\cdot)$ satisfying (B3), the smoothed normalized margin $\tilde{\gamma}({\bm{\theta}})$ of ${\bm{\theta}}$ is defined as [...] where $\ell^{-1}(\cdot)$ is the inverse function of $\ell(\cdot)$ and $\rho:=\|{\bm{\theta}}\|_{2}$.
```

## Remarks

- The smoothing is a LogSumExp approximation of the smallest margin: the source writes $\log \frac{1}{\mathcal{L}} = -\mathrm{LSE}(-q_1, \dots, -q_N)$, which lies between the smallest margin and that margin plus $\log N$.
- For the logistic loss $\ell(q) = \log(1 + \exp(-q))$, the inverse function gives $\tilde\gamma = \lVert \theta \rVert^{-L} \log \frac{1}{\exp(\mathcal{L}) - 1}$; for the exponential loss it reduces to the formula above.
- The source also defines a third smoothed margin for [[Gradient descent (definition)|gradient descent]], which it shows approximates the normalized margin multiplicatively rather than additively; it is technical and stated only in the source's Appendix E.
- The normalized margin of the multi-homogeneous case, such as a convolutional network without bias terms, divides by the product of the norms of the layers' weights rather than by one norm to the power $L$ (the source's Eq. (4)).
