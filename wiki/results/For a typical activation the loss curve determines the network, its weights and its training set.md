---
type: result
summary: "For a typical activation the exact loss curve of almost every run determines the depth, the widths, the weights and the data, up to the order of units and examples and rotations. No continuous exact state is smaller than the weights."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: every-small-run-has-its-own-loss-curve
assumes: ["[[Typical activation]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Training sets outside a null set]]", "[[Starts outside a null set]]"]
uses: ["[[Predictive summary of training]]", "[[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]]"]
models: []
independent-of: [regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

A [[Multilayer perceptron|fully connected network]] without biases has $L\ge2$ layers, hidden widths $m_1,\ldots,m_{L-1}$ and $c$ outputs. All layers are trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] $\mathcal{L}=\frac12\sum_i\lVert f(x_i)-y_i\rVert^2$ of $n$ examples in $\mathbb{R}^d$. A *run* is such a network with its start and its training set. Its *shape* is the list of $L$, the widths, $c$, $n$ and $d$.

Some changes of a run never change its loss curve: another order of the units in a hidden layer, another order of the examples, a rotation or reflection of the inputs together with the first weight vectors, one of the outputs together with the labels, and a change of the first weight vectors orthogonal to all inputs. Two runs are *equivalent* if such changes carry one into the other, where spaces of inputs or outputs may be put into larger ones. So equivalent runs have the same depth, the same widths and the same number of examples.

**1. One loss curve determines the run.** Take two shapes, equal or different. For a [[Typical activation|typical activation]], where the degree $r_0$ may depend on the two shapes, the following holds for all pairs of runs of these shapes outside a null set of runs of each shape. If their loss curves agree from the start on for some time, however short, then the runs are equivalent. The null set is explicit: the runs that are not regular in the sense below.

**2. No smaller state, at any depth.** Let $q=\min(n,d)$ and

$$N=m_1q+\sum_{l=2}^{L}m_lm_{l-1},\qquad m_L=c .$$

This is the number of the weights that a typical training set sees. For a typical activation, $n\ge c$ and [[Training sets outside a null set|almost every training set]], every exact [[Predictive summary of training|predictive summary]] of gradient flow on any nonempty open set of starts has at least $N$ numbers. The $N$ weights are such a summary.

**3. Finitely many numbers.** Let $c=1$ and $M=N+n+qn-\frac{q(q-1)}2$. For a typical activation almost every run has a neighbourhood in which the present loss and its first $M-1$ derivatives in time determine the run up to equivalence. If $\varphi_0$ in the definition of a typical activation is real-analytic, then for almost every learning rate the same holds for [[Gradient descent (definition)|gradient descent]] and the losses after the next $M-1$ steps, and so does part 2.

**4. A test for one activation.** Let the activation be real-analytic and $c=1$. If the loss and its first $M-1$ derivatives, as functions of the start and the training set, have independent differentials at one run of a shape, then parts 2 and 3 hold for this activation and this shape.

> [!notation]
> - $c$ — the number of outputs. $m_L$ is another name for it.
> - $q$ — the smaller of the number of examples and the input dimension.
> - $N$ — the number of weights that the training set sees.
> - $M$ — the number of these weights, labels and independent inner products of inputs together, for one output.
> - $u$ — a pair of a hidden unit and a training example: the layer $l$, the unit $j$ and the example $i$.
> - $z_u$ — the input of this unit on this example.
> - $h_i^{(l)}$ — the vector of the values of the units of the layer $l$ on the example $i$.
> - $r_i$ — the vector of the errors on the example $i$, the outputs less the labels.
> - $\delta_u$ — the derivative of the loss in the value of the unit on the example.
> - $g$ — an expression in the sense of step 2.
> - $P$ — the number of all entries of the weights, inputs and labels of the runs that are considered.
> - $\nu$ — the highest order of a derivative in time that is used.
> - $\zeta$ — a value of $z_u$.
> - $\xi$ — the coefficients of the polynomial that is added to the activation.
> - $\gamma$ — the vector of the numbers $\varphi^{(k)}(\zeta)$ in the proof of Lemma 1.
> - $\bar u$ — the partner of $u$ in the other run.
> - $s_u$ — a free number in the place of the slope of the activation.
> - $\tau_l$ — the order of the units of the layer $l$ in the other run. $\varsigma$ is the order of the examples.
> - $D_1$ — the difference of the inner products of the columns of the last weight matrix in the two runs.
> - $D_2$ — the difference of the inner products of the errors in the two runs.
> - $F_k$ — the derivative of order $k$ of the loss at the time zero, as a function of the run.
> - $\mathcal{Q}$ — a minor, as a polynomial in the weights, the data and the derivatives of the activation.

## Proof

The idea is this. The derivative of order $k$ of the loss in time contains the derivative of order $k$ of the activation at the inputs of all units on all examples. For a typical activation these are new, free numbers at each order. So each order gives one new equation that two runs with the same curve have to satisfy, for as many orders as we like. The runs have finitely many parameters. So the equations can only hold if the new numbers drop out, and this ties the units of the two runs to each other, one by one.

**Notation.** Let $u=(l,j,i)$ stand for the unit $j$ of the hidden layer $l$ on the example $i$. Let $z_u$ be its input and $\varphi(z_u)$ its value, $h_i^{(l)}\in\mathbb{R}^{m_l}$ the vector of the values of the layer $l$, and $h_i^{(0)}=x_i$. Let $r_i=f(x_i)-y_i\in\mathbb{R}^c$, and let $\delta_u$ be the derivative of the loss in the value $\varphi(z_u)$, with its effect through the layers above:

$$\delta_{(L-1,j,i)}=\bigl(W^{(L)\top}r_i\bigr)_j,\qquad\delta_{(l,j,i)}=\sum_{j'}W^{(l+1)}_{j'j}\,\varphi'(z_{u'})\,\delta_{u'},\quad u'=(l+1,j',i).\tag{1}$$

Gradient flow is $\dot W^{(L)}=-\sum_ir_ih_i^{(L-1)\top}$ and $\dot W^{(l)}_{j\cdot}=-\sum_i\delta_u\,\varphi'(z_u)\,h_i^{(l-1)\top}$ with $u=(l,j,i)$. Hence

$$\dot z_{(l,j,i)}=\sum_{j'}W^{(l)}_{jj'}\,\varphi'(z_{u'})\,\dot z_{u'}-\sum_{i'}\bigl(h_{i'}^{(l-1)}\cdot h_i^{(l-1)}\bigr)\varphi'(z_{u''})\,\delta_{u''}\tag{2}$$

with $u'=(l-1,j',i)$ and $u''=(l,j,i')$. For $l=1$ the first sum is absent.

A run is *regular* if at $t=0$

- (a) the numbers $z_u$ are all different, and no $\dot z_u$ and no $\delta_u$ is zero,
- (b) no entry of $W^{(2)},\ldots,W^{(L-1)}$ is zero,
- (c) no inner product $x_i\cdot x_{i'}$ and $h_i^{(l)}\cdot h_{i'}^{(l)}$ with $1\le l\le L-2$ is zero, also for $i=i'$, and the lengths $\lVert x_i\rVert$ are all different.

### Step 1: almost every run is regular

Fix a shape. For a typical activation and almost every run the $z_u$ are all different, and more: if the run and $\xi$ are drawn from a law with a density, then so are the entries of the run together with all numbers $\varphi(z_u)$ and $\varphi'(z_u)$, if $\xi$ has at least twice as many entries as there are $u$. In the first layer the $z_u$ do not depend on $\xi$, and they are different for almost every run. Let them be different up to the layer $l$. Fix the run and the values and slopes in the layers below $l$. This fixes all $z_u$ up to the layer $l$ and leaves an affine space of $\xi$. The values and slopes at the points of the layer $l$ are independent affine functions on it, because a polynomial with given values and slopes at different points exists. So they have a density. The $z_u$ of the next layer are the numbers $W^{(l+1)}_{j\cdot}h_i^{(l)}$. For almost all values they are different from each other and from those before, because they are different polynomials.

Each condition in (a), (b) and (c) says that a polynomial in the entries of the run and the numbers $\varphi(z_u)$, $\varphi'(z_u)$ is not zero, and none of these polynomials is the zero polynomial. For $\dot z_u$ this is seen from (2) with zero slopes in the layers below. So for almost every pair of a run and a $\xi$ the run is regular. By the theorem of Fubini, for almost every $\xi$ almost every run is regular.

### Step 2: the highest derivative of the activation

An *expression* is a polynomial in the entries of the run and the numbers $\varphi(z_u)$ and $\varphi'(z_u)$. Examples are $z_u$, $\delta_u$, $\dot z_u$ and $\dot{\mathcal{L}}$. The derivative in time of an entry of the weights is an expression, and that of $\varphi^{(k)}(z_u)$ is $\varphi^{(k+1)}(z_u)\,\dot z_u$. So for every expression $g$ and $k\ge1$

$$\frac{\mathrm{d}^kg}{\mathrm{d}t^k}=\sum_u\frac{\partial g}{\partial\varphi'(z_u)}\,\dot z_u^k\,\varphi^{(k+1)}(z_u)+\text{a polynomial in the entries and the }\varphi^{(k')}(z_u),\ k'\le k.\tag{3}$$

For the loss we have

$$\frac{\partial\dot{\mathcal{L}}}{\partial\varphi'(z_u)}=2\,\delta_u\,\dot z_u.\tag{4}$$

Indeed the gradient of the loss in the weights contains the slope at $u$ only in the term $\delta_u\,\varphi'(z_u)\,\nabla z_u$, where neither $\delta_u$ nor $\nabla z_u$ contains it. So the derivative of $\dot{\mathcal{L}}=-\lVert\nabla\mathcal{L}\rVert^2$ is $-2\,\delta_u\,\nabla\mathcal{L}\cdot\nabla z_u=2\,\delta_u\,\dot z_u$.

### Step 3: too many equations

Now consider two runs together, of two fixed shapes. $u$ runs over the pairs of both runs, $P$ is the number of all entries of both, and expressions may contain the numbers of both. Put all $u$ with the same value of $z_u$ at $t=0$ into one *class*.

**Lemma 1.** *Let finitely many expressions and a number $\nu$ be given. For a typical activation the following holds for all pairs of runs of the two shapes and each of these expressions $g$. If $g$ is zero along the two runs for a short time, then for all $k\in\{1,\ldots,\nu\}$ with at most $P$ exceptions*

$$\sum_{u\in\text{class}}\frac{\partial g}{\partial\varphi'(z_u)}\,\dot z_u^k=0\quad\text{for every class, at }t=0.\tag{5}$$

*Proof.* Suppose that this fails for some $\xi$. Then there are an expression $g$, a division into classes, a set $T$ of $P+1$ orders $k\le\nu$, and for each $k\in T$ a class for which the sum in (5) is not zero. There are finitely many such choices, so fix one. Let $\zeta_1,\ldots,\zeta_\kappa$ be the values of $z_u$ in the classes, and let $\gamma$ be the vector of the $\kappa(\nu+2)$ numbers $\varphi^{(k)}(\zeta_e)$ with $k\le\nu+1$. By (3) the derivative of $g$ of order $k\in T$ gives the equation

$$\sum_{e}\Bigl(\sum_{u\in e}\frac{\partial g}{\partial\varphi'(z_u)}\,\dot z_u^k\Bigr)\varphi^{(k+1)}(\zeta_e)+(\text{terms with orders}\le k)=0 .$$

The factors in brackets depend on the entries and the numbers of the orders $0$ and $1$ only, and one of them is not zero. So the equation determines one of the numbers of order $k+1$ from the entries, the other numbers of this order and those of lower orders. Hence the entries together with $\gamma$ lie in a finite union of smooth images of open sets of dimension $P+\kappa(\nu+2)-(P+1)$. They determine the different points $\zeta_e$. Let $r+1\ge\kappa(\nu+2)$. The polynomials of degree at most $r$ whose derivatives up to the order $\nu+1$ have given values at the $\zeta_e$ form an affine space of dimension $r+1-\kappa(\nu+2)$, which depends smoothly on the points and the values. So the vectors $\xi$ for which the lemma fails lie in a finite union of smooth images of open sets of dimension

$$P+\kappa(\nu+2)-(P+1)+r+1-\kappa(\nu+2)=r .$$

This is a null set in $\mathbb{R}^{r+1}$. The number $\kappa$ is at most the number of all $u$, so the bound on $r$ depends on the shapes and $\nu$ only. $\square$

### Step 4: the units of the two runs form pairs

Let both runs be regular, and let their losses agree for a short time. Apply Lemma 1 to the difference of the two expressions $\dot{\mathcal{L}}$ with $\nu=2P+2$. There are at most $P$ exceptions, so (5) holds for two orders $k$ and $k+1$. By (a) a class contains at most one $u$ of each run. By (4) a class with only one $u$ gives $2\delta_u\dot z_u^{k+1}=0$, which (a) excludes. So each class has one $u$ of the first run and one $\bar u$ of the second, its *partner*, and

$$\delta_u\,\dot z_u^{k+1}=\delta_{\bar u}\,\dot z_{\bar u}^{k+1},\qquad\delta_u\,\dot z_u^{k+2}=\delta_{\bar u}\,\dot z_{\bar u}^{k+2}.$$

Hence $\dot z_u=\dot z_{\bar u}$ and $\delta_u=\delta_{\bar u}$ at $t=0$. Condition (a) holds for a short time, and the runs from a later time also have the same loss curve. So the same is true at each time in a short interval. The partners do not change there, because the $z_u$ are continuous and different. So for a short time and for all $u$

$$z_u=z_{\bar u},\qquad\dot z_u=\dot z_{\bar u},\qquad\delta_u=\delta_{\bar u}.\tag{6}$$

### Step 5: the slopes are free

**Lemma 2.** *For a typical activation let two regular runs satisfy (6) for a short time, where $u\mapsto\bar u$ is a one-to-one map between the pairs of the two runs, and let the expression $g$ be zero along the two runs. Then $g$ stays zero at each time in a short interval if the slopes $\varphi'(z_u)=\varphi'(z_{\bar u})$ in it are replaced by arbitrary numbers $s_u=s_{\bar u}$, while the entries and the values $\varphi(z_u)$ are kept.*

*Proof.* By (a), which holds for a short time, the classes are the pairs $\{u,\bar u\}$, and $\dot z_u=\dot z_{\bar u}\neq0$. By Lemma 1 with $\nu=P+1$ the derivative of $g$ in the common slope of $u$ and $\bar u$ is zero, at $t=0$ and in the same way at each time in the short interval. This derivative is again an expression that is zero along the runs. Repeat this. So all derivatives of all orders of $g$ in the common slopes are zero at the actual slopes. As a polynomial in the slopes $g$ is then zero. For given shapes this uses finitely many expressions: the derivatives of $g$ for all ways to form pairs. $\square$

Apply Lemma 2 to the three differences in (6). Write $\delta_u(s)$ and $\dot z_u(s)$ for the polynomials in free slopes $s$ that (1) and (2) define, with the actual entries and values. Then for all $s$

$$\delta_u(s)=\delta_{\bar u}(s),\qquad\dot z_u(s)=\dot z_{\bar u}(s).\tag{7}$$

### Step 6: the network and the training set

*Layers and examples.* By (1) the polynomial $\delta_{(l,j,i)}(s)$ is a sum over the paths from the unit to the last hidden layer. Different paths have different products of slopes, and by (a) and (b) no coefficient is zero. So it contains the slope $s_{u'}$ exactly if $u'$ belongs to the same example and to a higher layer. By (7) partners have this relation in both runs or in none. The longest sequence in which each member has this relation to the next has $L-1$ members, so both runs have the same depth, and partners are in the same layer. If $L\ge3$, two pairs $u$ belong to the same example exactly if one can get from one to the other in steps, up or down, each between two that have this relation. So then partners of one example belong to one example.

*Units.* Set all slopes below the layer $l$ to zero. By (2)

$$\dot z_{(l,j,i)}(s)=-\sum_{i'}\bigl(h_{i'}^{(l-1)}\cdot h_i^{(l-1)}\bigr)\,s_{(l,j,i')}\,\delta_{(l,j,i')}(s).\tag{8}$$

By (c) this contains a slope $s_{u'}$ of the layer $l$ exactly if $u'$ belongs to the same unit $j$. So partners of one unit belong to one unit. The number of examples is the number of the $u$ that belong to one unit, so it is the same in both runs, and so is each width.

*The order of the examples.* For $L\ge3$ we have seen that there are an order $\varsigma$ of the examples and orders $\tau_l$ of the units such that the partner of $(l,j,i)$ is $(l,\tau_l(j),\varsigma(i))$. For $L=2$ we only know that the partner of $(1,j,i)$ is $(1,\tau_1(j),\varsigma_j(i))$. The coefficient of the slope at $u=(1,j,i)$ in $\dot z_u(s)$ is $-\lVert x_i\rVert^2\delta_u$. So $x_i$ and the example $\varsigma_j(i)$ of the other run have the same length for each $j$, and by (c) $\varsigma_j$ does not depend on $j$. From now on let units and examples of the second run be in the order of their partners.

*Inputs and weights.* By (8) with $l=1$, and because $\delta_{(1,j,i')}(s)$ is the same polynomial in both runs and not zero, the inner products $x_i\cdot x_{i'}$ agree. The same argument for (1) shows that $W^{(l+1)}_{j'j}$, the coefficient of $s_{u'}\delta_{u'}(s)$, agrees for $1\le l\le L-2$. The numbers $z_{(1,j,i)}=W^{(1)}_{j\cdot}x_i$ agree by (6). So the inputs of the two runs differ by a rotation or reflection, and the components of the first weight vectors in the span of the inputs differ by the same one.

*Outputs and labels.* Let $W=W^{(L)}$, $h=(h_1^{(L-1)},\ldots,h_n^{(L-1)})$ and $R=(r_1,\ldots,r_n)$. The entries of $W^\top R$ are the $\delta_u$ of the last hidden layer, so $W^\top R$ agrees in both runs, and so does $h$. Lemma 2 applies to the time derivative of the difference as well. From $\dot W=-Rh^\top$ and $\dot R=\dot Wh+W\dot h$ this derivative is

$$\tfrac{\mathrm{d}}{\mathrm{d}t}W^\top R=-h\,R^\top R-W^\top R\,h^\top h+W^\top W\,\dot h(s),\qquad\dot h_{ji}(s)=s_u\,\dot z_u(s),\quad u=(L-1,j,i).$$

Let $D_1$ and $D_2$ be the differences of $W^\top W$ and of $R^\top R$ in the two runs. So $hD_2=D_1\dot h(s)$ for all $s$. For $s=0$ this gives $hD_2=0$, and then $D_1\dot h(s)=0$. Let $s$ be one at a single $u=(L-1,j,i)$ and zero elsewhere. By (8) the only entry of $\dot h(s)$ that is not zero is that of $j$ and $i$, namely $-\lVert h_i^{(L-2)}\rVert^2\delta_u$. So the column $j$ of $D_1$ is zero, and $D_1=0$. Now take the time derivative of $hD_2=0$. From $\frac{\mathrm{d}}{\mathrm{d}t}R^\top R=-R^\top Rh^\top h+R^\top W\dot h$ plus its transpose we get $\dot D_2=-D_2h^\top h-h^\top hD_2=0$. So $\dot h(s)D_2=0$ for all $s$, and with the same $s$ as before the row $i$ of $D_2$ is zero. So $D_2=0$.

So all inner products between the columns of $W$ and $R$ agree. Hence one rotation or reflection of the outputs carries $W$ and $R$ of the first run into those of the second. The labels are the columns of $Wh-R$, so it carries them as well. This proves part 1.

### Step 7: the other parts

*Part 2.* For almost every training set almost every start gives a regular run, and the labels span $\mathbb{R}^c$. Take a regular start in the open set and a small ball around it in the space of the $N$ weights that the training set sees. If two starts in the ball have the same loss curve, then they are equivalent, as runs with the same training set. The $z_u$ of the first start are different, so in a small ball partners are the same $u$. So the weights below the last layer agree, and a rotation or reflection of the outputs that keeps all labels carries the last matrices into each other. It is the identity, because the labels span $\mathbb{R}^c$. So the start is determined by its loss curve and hence by any exact summary. A summary is continuous, and a continuous map that is one-to-one on an open set of $\mathbb{R}^N$ has at least $N$ components, by the invariance of domain.

*Part 3.* The quantities $W^{(1)}X^\top$, $W^{(2)},\ldots,W^{(L)}$, $y$, $XX^\top$ determine a run with one output up to a rotation of the inputs. Near a typical run they form a manifold of dimension $M$. Let $F_k$ be the derivative of order $k$ of the loss at $t=0$, as a function on it. First let the activation be a typical polynomial, so that part 1 holds and the $F_k$ are analytic. Let $M'$ be the largest dimension of the span of the differentials of all $F_k$. By the argument at the start of the proof of [[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]] it is reached by the first $M'$ of them near some regular run, and there all $F_k$ are constant on the sets where these are constant. If $M'<M$, such a set contains two different points that are as close as we like. They have the same loss curve and are not equivalent, because near a regular run the partners are the same $u$ and the outputs cannot change their sign. This contradicts part 1. So $M'=M$, and a minor $\mathcal{Q}$ of size $M$ of the differentials of $F_0,\ldots,F_{M-1}$ is not zero somewhere. It is a polynomial in the entries of the run and the numbers $\varphi^{(k)}(z_u)$ with $k\le M$.

For any $\varphi_0$ and almost all $\xi$ and runs these entries and numbers have a law with a density, as in step 1, if $\xi$ has at least $M+1$ entries for each $u$. So $\mathcal{Q}\neq0$ for almost every $\xi$ and almost every run. There $F_0,\ldots,F_{M-1}$ are local coordinates by the inverse function theorem.

For gradient descent the loss after $k$ steps is a real-analytic function of the learning rate $\eta$, the run and $\xi$. For $\eta\to0$ the difference of order $k$ of the first losses, divided by $\eta^k$, tends to $F_k$, together with its differentials. So the minor for gradient descent is not zero for small $\eta$ at a run with $\mathcal{Q}\neq0$, and hence it is not zero for almost all $\eta$, runs and $\xi$. Then $N$ of the losses are local coordinates for the $N$ weights at almost every start, and the bound of part 2 follows as before.

*Part 4.* For a real-analytic activation the minor is a real-analytic function of the run. If it is not zero at one run, it is zero on a null set only. The rest is as in part 3. $\square$

## Evidence

- **All small runs.** In the experiment all numbers are integers modulo 13, and the activation has random derivatives at each of the 13 points. For six small shapes there are 1,555,272 regular runs up to equivalence, not counting those with two outputs whose labels are parallel to the last weights. The first 16 numbers of their loss curves, the loss and 15 derivatives in time, are different for all of them, also between different shapes.
- **Local ranks.** The experiment `what-a-loss-curve-tells-about-the-data` computes the rank of part 4 modulo a prime, with free values of the hidden units. A minor that is not zero there is a nonzero polynomial with integer coefficients in the entries and these values. For the three activations tried, the values are rational functions of the numbers $\exp(z_u)$. As functions of the run, the entries and the $z_u$ of all layers are linearly independent over the rational numbers, also up to constants. By Ax's theorem, which is Schanuel's conjecture for functions, the entries and the $\exp(z_u)$ then satisfy no polynomial equation. So the minor is not zero at almost every real run, and part 4 applies. The rank $M$ was found in each of 495 cases with the hyperbolic tangent, the logistic function and the exponential function: one to three hidden layers with up to three units, one to three inputs and up to six examples. In 417 of them there are fewer examples than weights. With two outputs the rank is $M$ for the larger $N$, plus the additional labels, less one for the rotation of the outputs, in each of 486 cases.

## Remarks

- **What it says.** An exact loss curve has one number at each time, but it contains the whole run: how deep and wide the network is, every weight that the training set sees, and the training set up to rotations. So for typical data and starts no continuous state with fewer numbers than these weights predicts the exact loss curve of such a network, at any depth. [[The loss curve of a two-layer network with an analytic nonlinear activation depends on every weight that the data see]] shows the second statement for two layers, one output and every analytic activation that is not affine.
- **It is not a practical way to read out data.** Most of the information is in very small changes of the curve. For one random draw of a network with the hyperbolic tangent, two inputs and four hidden units on five examples part 3 has 26 numbers. Only 8 independent changes of size one move its loss curve by more than $10^{-2}$ in the root mean square over the time $40$, 14 by more than $10^{-4}$ and 18 by more than $10^{-6}$. These counts change with the draw. [[A few numbers predict lazy training up to a fixed error and all of them are needed relative to the current loss]] has bounds of this kind for lazy training.
- **The landscape.** If the run goes into a minimum that is isolated and generic, an exact curve also determines [[The loss curve of a run into a generic minimum determines the whole loss landscape|the loss at all weights]], up to a rotation and a shift, for every analytic loss and without knowing that it comes from a network. Part 1 here needs no minimum and only a short piece of the curve, but it uses that the loss is that of a network.
- **Odd activations.** An odd activation such as the hyperbolic tangent has more changes that leave the curve as it is: the sign of a hidden unit together with its weights, and the sign of an input together with its label. The proof shows for typical odd activations, where only odd powers are added to an odd $\varphi_0$, that there are no others. In (a) the numbers $\lvert z_u\rvert$ then have to be different and not zero, which again holds outside a null set. Classes consist of the $u$ with the same $\lvert z_u\rvert$, partners agree up to one sign for $z_u$ and $\delta_u$ together, and the slopes, which are even, are shared. By (1) and (8) the sign of a partner is the product of one sign for the unit and one for the example. After these signs are changed in one run, all partners agree, and the rest of step 6 applies as it stands. In the experiment all 417,024 runs that are listed for a random odd activation have different curves up to these changes.
- **Exceptions.** For a polynomial of a fixed degree the loss depends on the training set only through finitely many moments, so with enough examples the curve cannot determine the training set. This is why the degree in [[Typical activation]] has to grow with the number of examples. In the experiment random polynomials of degree 3 still separate all runs of the small shapes. Those of degree 2 do not, because a parabola is symmetric about its axis. Two-layer linear networks have [[The smallest exact state of a wide two-layer linear network is its function together with its tangent kernel|a much smaller exact state]]. Whether part 1 holds for every real-analytic activation that is not a polynomial, up to the symmetries of the activation, is open.
- **Other architectures.** Steps 2 to 5 do not use how the units are connected. For every network that applies one typical activation to its units, two runs that satisfy (a) and have the same loss curve have the same units, in the sense of (6), and every identity between them holds for free slopes. What this means for the weights is then a question of algebra, as in step 6.
- **Biases.** With biases in the hidden layers the inner products in (2) grow by one. The same proof works if the condition (c) is read with these numbers and a bias is counted as a weight of an additional input or unit with the value one. In $N$ the first layer then has $m_1\min(n,d+1)$ weights, each later hidden layer $m_l(m_{l-1}+1)$ and the last layer $c\,m_{L-1}$ as before, while the part $qn-\frac{q(q-1)}2$ of $M$ stays as it is. A bias of the outputs can be moved together with all labels without any change of the curve.
- **Earlier work.** [[yang2026spectral]] has a theorem of this kind for one model: units with the centred square of their input, output weights fixed at one, Gaussian inputs, and a positive definite teacher matrix whose eigenvalues are linearly independent over the rational numbers. One exact loss curve determines the matrix $W^{(1)\top}W^{(1)}$ at the start, if it is positive definite, up to a conjugation with a diagonal matrix of signs in an eigenbasis of the teacher (Theorem 6.1). If the teacher is unknown, it determines the dimension, the teacher and this matrix up to a common rotation or reflection, provided that the inverses of the two matrices differ in every diagonal entry in that basis (Theorem 6.4). For networks of cells in which each cell has its own generic function, [[joly2012observation]] proves that the trajectory of a cell that all others act on determines the trajectories of all cells, except perhaps of those that are constant (Theorem 1.2). The functions are known there, and the case that several cells share a function is left to future work. In training, all functions are built from one activation. A theorem of [[takens1981detecting]] says that on a compact manifold, for a generic pair of a vector field and an output, the output and its first derivatives, twice as many as there are dimensions, determine the state (Theorem 3). It does not cover training, where the output is the loss whose gradient is the vector field. If the loss of a ReLU network is known at all weights and not only along one run, it determines the inputs up to a factor each, the depth and the widths ([[sannai2018reconstruction]], Theorem 1.1).
