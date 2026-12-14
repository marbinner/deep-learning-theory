---
type: result
summary: In the bias-free layer-peeled model, two equally frequent rare classes must have identical classifier rows at every global optimum once enough other classes are sufficiently frequent.
rigor: proved
kind: theorem
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neural collapse]]", "[[Unconstrained features model]]"]
assumes: ["[[Layer-peeled model]]", "[[Cross-entropy loss]]", "[[Feature dimension at least the number of classes]]", "[[Two classes have the same sample count]]"]
independent-of: [initialization, algorithm, regime]
models: ["[[Unconstrained features model]]"]
review: draft
---

Does the [[Minority classifiers collapse to a single vector when the imbalance ratio is large|limiting equality of minority classifier rows]] already hold at a finite ratio? Here is a sufficient bound.

In the bias-free [[Layer-peeled model|layer-peeled model]], minimize mean [[Cross-entropy loss|cross-entropy]] with feature dimension $m\geq C$. The mean squared classifier row norm is at most $E>0$. The mean squared feature norm, averaged first within each class and then uniformly over classes, is at most $F>0$.

Suppose [[Two classes have the same sample count|two classes]] $a$ and $a'$ each have $r$ examples. Let $k\geq 1$ other classes each have at least $q$ examples. If

$$\frac{q}{r}>1+\frac{1}{C-1}\exp\!\left(\frac{C^2\sqrt{EF}}{k(C-1)}\right),$$

then **every global minimizer** has identical classifier rows $w_a=w_{a'}$. In particular, if all minority classes have the same size, the bound applies to every pair using the same set of majority classes.

For four classes with counts $6,6,1,1$ and $E=F=1$, the right side for $k=2$ is $1+\exp(8/3)/3$, about $5.80$. The two singleton classes must share a classifier row. The bound does not determine the smallest ratio that forces equality.

> [!notation]
> - $q$ — a lower bound on the count in each of the $k$ selected other classes.

```figure
id: layer-peeled-finite-ratio
title: A sufficient ratio for two minority classifiers to coincide
about: Each curve takes two minority classes and all remaining classes as the comparison group. A ratio above the curve guarantees equality. The curves show sufficient bounds from the proof, not measured transition points. The horizontal axis is the geometric mean of the two squared norm budgets.
x: geometric mean of the budgets | 0.05 .. 2
y: sufficient ratio bound | 1 .. 100 | log
series: four classes | 1+exp(16*x/6)/3
series: six classes | 1+exp(36*x/20)/5
series: ten classes | 1+exp(100*x/72)/9
```

## Proof

**Reduce to one column per class.** Replace the features in each class by their mean. Convexity of the loss in the scores and convexity of the squared norm show that neither the objective nor the feature budget increases. Any optimum therefore yields a reduced optimum with the very same classifier. Conversely, class means can be repeated to give a feasible full solution.

Write $W$ for the classifier, $U$ for the matrix of class means and $Z=WU$ for the square matrix of scores. Column $j$ corresponds to examples of class $j$. Use the Frobenius norm. The reduced constraints are $\lVert W\rVert_{\mathrm{F}}^2\leq CE$ and $\lVert U\rVert_{\mathrm{F}}^2\leq CF$. They give exactly the ball

$$\lVert Z\rVert_\star\leq \tau,\qquad \tau=C\sqrt{EF},$$

where the nuclear norm is the sum of the singular values. Indeed, for any matrix $M$ of [[Induced operator norm|Euclidean operator norm]] at most one,

$$\langle M,WU\rangle=\langle W,MU^\top\rangle\leq\lVert W\rVert_{\mathrm{F}}\lVert U\rVert_{\mathrm{F}}.$$

The maximum on the left is the nuclear norm. Expand in singular vectors and take $M$ to map each right singular vector to its left partner. Conversely, split each singular value into two square roots, one in each factor. Each squared Frobenius norm is then $\lVert Z\rVert_\star$. Multiply the first factor by $(E/F)^{1/4}$ and the second by its reciprocal, padding with zeros to feature dimension $m$. Both bounds hold.

**Choose one gradient that tests every optimum.** The reduced loss is

$$\Phi(Z)=\sum_{j=1}^C\frac{n_j}{n}\left(\log\sum_{i=1}^C\exp(Z_{ij})-Z_{jj}\right).$$

Swapping $a,a'$ simultaneously in rows and columns preserves both loss and feasibility. Average any optimum with its swap. By convexity the average is an optimum $Z_0$ fixed by this swap. Put $G=\nabla\Phi(Z_0)$ and let $g$ be its operator norm. The gradient is nonzero because a finite softmax assigns positive mass to every class.

First-order optimality gives $\langle G,Z-Z_0\rangle\geq 0$ on the ball. The minimum of the linear functional is $-\tau g$, attained by a negative rank-one product of leading singular vectors scaled by $\tau$. For any other optimum convexity gives the reverse inequality, since $\Phi(Z)=\Phi(Z_0)$. Thus **all** optimal factorizations satisfy

$$\tau g=-\langle G,WU\rangle
\leq\lVert G^\top W\rVert_{\mathrm{F}}\lVert U\rVert_{\mathrm{F}}
\leq g\lVert W\rVert_{\mathrm{F}}\lVert U\rVert_{\mathrm{F}}\leq\tau g.$$

Equality forces each column of $W$ into the top eigenspace of $GG^\top$. Indeed, the squared norm inequality for $G^\top W$ is the sum of the corresponding inequalities for the columns.

**Bound the gradient on the contrast of the pair.** Let $v=(e_a-e_{a'})/\sqrt{2}$, with $e_j$ the coordinate vectors. Since the loss is invariant under the simultaneous swap and $Z_0$ is fixed, the gradient is fixed by the same swap of rows and columns. Thus both $G$ and its transpose commute with the permutation matrix. Its negative eigenspace is the line spanned by $v$, so $Gv=G^\top v=\beta v$ for some scalar $\beta$.

Write $P_{ij}$ for the softmax probability of row $i$ in column $j$ of $Z_0$. Differentiation gives $\beta=(r/n)(P_{aa}-P_{a'a}-1)$. In fact $(Z_0)_{aa}\geq (Z_0)_{a'a}$. Otherwise swapping the two rows alone would increase both target scores in columns $a,a'$ by symmetry, preserve every log-sum-exp and respect the nuclear norm bound. That would lower the loss. Hence $P_{aa}\geq P_{a'a}$ and $|\beta|\leq r/n$.

**Find a larger gradient in a frequent class.** Let $J$ be the $k$ comparison classes. Write $\delta_j$ for the target score of column $j$ minus the mean of its other scores. If $Q$ subtracts the coordinate mean and $D_J$ is diagonal with ones on $J$ and zeros elsewhere, then

$$\sum_{j\in J}\delta_j=\frac{C}{C-1}\langle QD_J,Z_0\rangle\leq\frac{C\tau}{C-1}.$$

Both projections have operator norm at most one. Some $j\in J$ therefore has $\delta_j\leq C\tau/(k(C-1))$. Applying Jensen's inequality to the exponentials of the other scores gives

$$g\geq|G_{jj}|=\frac{n_j}{n}(1-P_{jj})
\geq\frac{q}{n}\frac{C-1}{\exp(\delta_j)+C-1}>\frac{r}{n}.$$

The strict inequality is exactly the sufficient ratio condition with the upper bound on $\delta_j$. Now $GG^\top v=\beta^2v$ with $\beta^2<g^2$. Orthogonality of distinct eigenspaces gives $v^\top W=0$ for every optimum, as required.

> [!notation]
> - $\mathrm{F}$ — Frobenius norm subscript.
> - $U$ — matrix of class mean features, one column per class.
> - $Z$ — score matrix, with $Z_0$ the chosen symmetric optimum.
> - $\tau$ — radius of the nuclear norm ball.
> - $M$ — a test matrix of operator norm at most one.
> - $\Phi$ — mean training loss on the reduced scores.
> - $G$ — gradient of the reduced loss at the symmetric optimum.
> - $g$ — largest singular value of that gradient.
> - $v$ — unit contrast of the two equally frequent classes.
> - $e_j$ — coordinate vector for class $j$.
> - $\beta$ — eigenvalue on the contrast.
> - $P$ — matrix of class probabilities.
> - $J$ — set of comparison labels.
> - $\delta_j$ — target score minus the mean competing score.
> - $Q$ — orthogonal projection onto vectors with coordinate sum zero.
> - $D_J$ — diagonal projection onto the comparison coordinates.

## Remarks

The argument uses the equal weight of each class in the feature budget and the weight of each **example** in the objective. This distinction matters when the class sizes differ. The result concerns global minimizers with free features. It gives no guarantee about the iterates of a trained network.
