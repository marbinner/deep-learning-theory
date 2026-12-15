---
type: result
summary: "If a rare word's loss splits into a strongly convex part of weight 1-eps and a bounded-smooth part of weight eps, its optimum stays within distance sqrt(4 eps G/(alpha - eps(alpha+beta))) of the convex part's optimum."
rigor: proved
kind: theorem
provenance: published
source: "[[gao2019representation]]"
locator: "Theorem 3"
assumes: ["[[One word's embedding is optimized with every other parameter fixed]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
shows: ["[[Anisotropy of embeddings]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Let $u$ be a $\alpha$-strongly convex function and $g$ a function whose Hessian is bounded below by $-\beta I$ and whose value is bounded by $G$ in absolute value. Let $u^\star$ be the optimum of $u$ and $u^\star_\varepsilon$ the optimum of $(1-\varepsilon) u + \varepsilon g$. If $\varepsilon < \alpha/(\alpha + \beta)$ then the two optima are close,

$$\lVert u^\star - u^\star_\varepsilon \rVert_2^2 \le \frac{4 \varepsilon G}{\alpha - \varepsilon(\alpha + \beta)}.$$

The paper applies it to the negative log-likelihood of a rare word: split the corpus into the sentences without the word, on which the loss is convex in the word's embedding and close to the loss of a word that never occurs, and the sentences with the word, on which it is bounded and smooth. When the sentences without the word carry most of the weight — their share is larger than $1-\varepsilon$ for small enough $\varepsilon$ — the optimum of the rare word's embedding is close to the optimum of the never-occurring word's loss, which by [[The set of uniformly negative directions is nonempty exactly when the convex hull of the hidden states excludes the origin]] is pulled toward a uniformly negative direction. Two low-frequency words have largely overlapping sets of sentences without them, hence similar convex parts and close optima, which is the paper's account of why the embeddings of rare words end up near each other.

```quote
Given an $\alpha$-strongly convex function $f(x)$ and a function $g(x)$ that satisfies its Hessian matrix $\mathbf{H}(g(x))\succ-\beta I$, where $I$ is the identity matrix, and $|g(x)|<B$. For a given $\epsilon>0$, let $x^{*}$ and $x^{*}_{\epsilon}$ be the optimum of $f(x)$ and $(1-\epsilon)f(x)+\epsilon g(x)$, respectively. If $\epsilon<\frac{\alpha}{\alpha+\beta}$, then $\parallel x^{*}-x_{\epsilon}^{*}\parallel_{2}^{2}\leq\frac{4\epsilon B}{\alpha-\epsilon(\alpha+\beta)}$.
```

> [!notation]
> - $u$ — the strongly convex function of the theorem; in the paper's application it is the part of the rare word's loss over the sentences without the word, which the source writes `L_A`. The theorem quotes it as `f`; the wiki reserves $f$ for the output of the model, so this note writes it $u$.
> - $g$ — the bounded-smooth function of the theorem; in the application it is the part over the sentences with the word, the source's `L_B`.
> - $\alpha$ — the strong convexity parameter of $u$, as in the theorem.
> - $\beta$ — the lower bound on the Hessian of $g$: every eigenvalue of its Hessian is greater than $-\beta$.
> - $G$ — the bound on $|g|$ in the theorem; the source writes it `B`, and the wiki reserves $B$ for the batch size, so this note gives the bound the letter $G$.
> - $\varepsilon$ — the weight the theorem gives the bounded-smooth part; the sentences without the word then carry $1-\varepsilon$ of the loss. The theorem quotes it as `\epsilon`; this wiki writes `\varepsilon`.

## Method

The source splits the negative log-likelihood of a rare word into the piece over the sentences without it and the piece over the sentences with it (its Section 4.2, Eqns. 3 to 5), states that the first piece is convex while the second is generally non-convex, and proves Theorem 3 in its appendix by comparing the optimality conditions of $u$ and $(1-\varepsilon) u + \varepsilon g$. The reading of the theorem for rare words is the paper's own discussion after it: the optima of two low-frequency words are close because their first-piece losses largely coincide.

## Remarks

- The theorem bounds the distance between the optimum of the full loss and the optimum of its convex part; it does not bound the embeddings of two rare words directly. The step from close optima to embeddings near each other is the paper's discussion (its Section 4.2), supported by its empirical observation, not a proved statement about trained models.
- The strong convexity of the convex part is assumed, not proved: the source says the optimum of the first piece of the loss can be unique when that piece is strongly convex, and the theorem takes it as given.
- The theorem is about one embedding against fixed hidden states, the setting of [[One word's embedding is optimized with every other parameter fixed]]; joint training can move the hidden states and the other embeddings at the same time.
- The source writes the two functions `f` and `g`, the weight `\epsilon` and the bound `B`; this note writes $u$, $g$, $\varepsilon$ and $G$, and the numbers of the theorem are the source's.