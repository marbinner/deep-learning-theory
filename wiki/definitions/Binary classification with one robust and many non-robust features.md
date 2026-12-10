---
type: definition
kind: object
axis: [data, target]
summary: A binary task whose first coordinate agrees with the label most of the time and whose other coordinates each carry a mean of order one over the square root of the dimension.
source: "[[tsipras2019robustness]]"
locator: "Section 2.1, Eq. (3)"
review: draft
---

The model **with one robust and many non-robust features** is a distribution on $\mathbb{R}^d \times \{\pm 1\}$. The label $y$ is uniform on $\{\pm 1\}$. The first coordinate of the input agrees with the label with probability $q \ge 1/2$ and disagrees with probability $1-q$. The remaining $d-1$ coordinates are independent draws from $\mathcal{N}(\mu y, 1)$, where $\mu$ is of order $1/\sqrt{d}$.

The first coordinate is the **robust feature**: it is correlated with the label and is not moved by a small perturbation. The others are the **non-robust features**: each of them alone carries almost no signal, but their average is a Gaussian with mean $\mu y$ and variance $1/(d-1)$, so it carries a signal of size $\mu\sqrt{d-1}$, of order one. A classifier that averages them reaches high standard accuracy, and an adversary that shifts each of them by $2\mu$ reverses the sign of that average.

> [!notation]
> - $q$ — the correlation probability of the robust feature: the probability that the first coordinate of the input agrees with the label.
> - $\mu$ — the mean of each weakly correlated coordinate, in the direction of the label: a positive number of order $1/\sqrt{d}$.

```quote
Our data model consists of input-label pairs $(x,y)$ sampled from a distribution $\mathcal{D}$ as follows:

$$y\stackrel{{\scriptstyle u.a.r}}{{\sim}}\{-1,+1\},\qquad x_{1}=\begin{cases}+y,&\text{w.p. }p\\
-y,&\text{w.p. }1-p\end{cases},\qquad x_{2},\ldots,x_{d+1}\stackrel{{\scriptstyle i.i.d}}{{\sim}}\mathcal{N}(\eta y,1),$$

(3)

where $\mathcal{N}(\mu,\sigma^{2})$ is a normal distribution with mean $\mu$ and variance $\sigma^{2}$, and $p\geq 0.5$. We chose $\eta$ to be large enough so that a simple classifier attains high standard accuracy (>$99\%$) – e.g. $\eta=\Theta(1/\sqrt{d})$ will suffice.
```

## Remarks

- The source writes the input in $\mathbb{R}^{d+1}$, with the robust feature $x_1$ and $d$ non-robust features, the correlation probability as `p` and the feature mean as `\eta`; this note writes the input in $\mathbb{R}^d$, with $d-1$ non-robust features, $q$ and $\mu$. The factor $1/(d-1)$ in place of $1/d$ changes no asymptotic statement, and the letters `p` and `\eta` are already taken in this wiki, for the number of parameters and for a learning rate.
- The source calls the two kinds of coordinate robust and non-robust features, and the paper's point is that the distinction is a property of the distribution and of the perturbation set, not of a classifier: any classifier that reaches high standard accuracy on this task has to use the non-robust coordinates.
- The two kinds of coordinate are what makes the task a counterexample to the view that robustness is only a matter of more samples: the paper shows that here the limit is in the distribution, and no number of samples removes it.
