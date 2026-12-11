---
type: assumption
summary: The frequency of every point of an unstructured discrete domain is drawn independently from a prior list of frequencies and the frequencies are normalized to sum to one.
axis: data
source: "[[feldman2020does]]"
locator: "Section 2.2"
review: draft
---

The domain $X$ is unstructured and discrete, with $N$ points, and the frequency of each point is chosen at random, independently of the others, from the list of possible frequencies $\rho = (\rho_1, \ldots, \rho_N)$, and the frequencies are then normalized to sum to $1$. Concretely, for every $x \in X$ one of the $N$ values of the list is drawn uniformly for $x$, and the probability mass function is $D(x) = p_x / \sum_{x \in X} p_x$, where $p_x$ is the value drawn for $x$. The resulting marginal distribution over the frequency of a single point is written $\bar\rho^N$.

```quote
The key assumption is that nothing is known a priori about the frequency of any individual point aside from a prior distribution over the individual frequencies. [...] In our model the frequency of each point in $X$ is chosen randomly and independently from the list of possible frequencies $\pi$ and then normalized to sum up to $1$.

More formally, let ${\mathcal{D}}_{\pi}^{X}$ denote the distribution over probability mass functions on $X$ defined as follows. For every $x\in X$, sample $p_{x}$ randomly, independently and uniformly from the elements of $\pi$. Define the corresponding probability mass function on $X$ as $D(x)=\frac{p_{x}}{\sum_{x\in X}p_{x}}$.
```

> [!notation]
> - $N$ — the number of points of the domain: the length of the list of possible frequencies. The source writes the domain as `X` with $|X| = N$.
> - $\rho$ — the frequency prior: the list of the $N$ possible frequencies from which the frequency of each point is drawn. The source writes `\pi`.
> - $D$ — the probability mass function on the domain: the drawn frequencies normalized to sum to $1$. The source writes the marginal distribution over mass functions as `${\mathcal{D}}_{\pi}^{X}`.
> - $\bar\rho^N$ — the marginal distribution over the frequency of a single point, induced by drawing the frequencies independently from the list and normalizing. The source writes `$\bar{\pi}^{N}$`.

## Remarks

- The source notes that the actual distribution of a single frequency is $\bar\rho^N$ rather than the list itself, and that the two are close: $\bar\rho^N$ is a slightly smoothed version of the list (Lemma 2.5 of the source).
- The condition is one condition on the data: it fixes how the input distribution is generated. It says nothing about the labels.
- A long-tailed prior is any list whose weight concentrates on small frequencies, such as the Zipf distribution in which the frequency of the $i$-th most frequent item is proportional to $1/i$; the condition itself does not require the tail.
- The source extends the construction to sampling from a general distribution over frequencies instead of the uniform distribution over a list (Section 2.2).
- The source writes the prior as `\pi`; this page writes it $\rho$, because $\pi$ is the ratio of the circumference of a circle to its diameter in this wiki's notation.