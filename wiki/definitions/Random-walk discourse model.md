---
type: definition
kind: object
axis: data
summary: A generative model of a corpus in which a discourse vector performs a random walk and each word is emitted with probability proportional to the exponential of its inner product with the discourse.
source: "[[arora2016latent]]"
locator: "Section 2, Equation (2.1) and the model details"
review: draft
---

The **random-walk discourse model** generates a corpus as a sequence of words. At step $t$ a discourse vector $c_t \in \mathbb{R}^r$ on the unit sphere represents what is being talked about, and the word $a$ is emitted with probability

$$\mathbb{P}\bigl[ a \text{ at time } t \mid c_t \bigr] = \frac{\exp(c_t^\top g_a)}{Z_{c_t}} , \qquad Z_{c_t} = \sum_{a \in \mathcal{W}} \exp(c_t^\top g_a) ,$$

where $g_a \in \mathbb{R}^r$ is a latent vector attached to the word, fixed for the whole corpus. The discourse vector moves by a slow random walk whose stationary distribution is uniform on the sphere, with a step of norm at most a small constant over the square root of the dimension, so that nearby words are generated under similar discourses. The word vectors are drawn independently from an isotropic prior: the direction is uniform on the sphere and the length is a random scalar whose expectation is of order one and which is bounded.

```quote
The model treats corpus generation as a dynamic process, where the $t$-th word is produced at step $t$. The process is driven by the random walk of a discourse vector $c_t \in \Re^d$. Its coordinates represent what is being talked about. [...] Each word has a (time-invariant) latent vector $v_w \in \Re^d$ that captures its correlations with the discourse vector. We model this bias with a log-linear word production model: [...] The discourse vector $c_t$ does a slow random walk (meaning that $c_{t+1}$ is obtained from $c_t$ by adding a small random displacement vector), so that nearby words are generated under similar discourses.
```

> [!notation]
> - $c_t$ — the discourse vector at step $t$: a vector on the unit sphere of $\mathbb{R}^r$ that represents what is being talked about.
> - $a$ — a word of the vocabulary.
> - $g_a$ — the latent vector of the word $a$; the source writes `v_w`.
> - $r$ — the embedding dimension: the number of entries of each vector.
> - $Z_{c_t}$ — the partition function of the word distribution under the discourse $c_t$; $Z$ is its typical value.
> - $\mathcal{W}$ — the vocabulary: the finite set of words that the corpus is made of.

## Remarks

- The source writes `d` for the dimension of the discourse space and `v_w` for the vector of a word; this page writes $r$ and $g_a$, because $d$ is the input dimension in the notation of the wiki.
- The source states three properties of the prior that the analysis uses: the expected length of the word vectors is a constant of order one, the length is bounded by a constant, and the walk moves by at most a small multiple of one over the square root of the dimension at each step (Section 2, model details).
- The model is a model of the corpus, not of a training algorithm: it says how words and their co-occurrences arise, and the vectors $g_a$ are its parameters rather than the output of an optimizer.
