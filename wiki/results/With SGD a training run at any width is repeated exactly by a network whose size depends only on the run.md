---
type: result
summary: "For every run of SGD on a network of any width there is a network that does the same run, with the same predictions on every batch. A bound on the number of its units depends on the number of processed examples and not on the width."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: narrow-twin-of-a-wide-network
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Recurrent networks]]", "[[Transformers]]"]
assumes: ["[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, objective, initialization, regime]
about: ["[[Overparameterization]]", "[[Lottery ticket hypothesis]]", "[[Infinite-width limits]]", "[[Mean-field limit]]"]
review: draft
---

A run of training with SGD on a wide network is a computation on units. Most of it happens inside the units. The units influence each other through sums over units and through products with weight matrices only, and a run contains a finite number of these. The theorem says that this number, and not the width, bounds the size that is enough for a network to do the same run.

**Programs on units.** There are finitely many units. They are divided into kinds, for example into hidden layers. Every unit $j$ has a weight $q_j>0$. In an ordinary network all these weights are one. A *vector* has a number for each unit of one kind. For two vectors of the same kind $\langle u,v\rangle=\sum_jq_ju_jv_j$. A *matrix* $A$ from one kind to another, or from a kind to itself, acts by $(A\cdot g)_k=\sum_jA_{kj}q_jg_j$, and its transpose by $(A^\top\cdot u)_j=\sum_kA_{kj}q_ku_k$. A *program* starts from given scalars, vectors and matrices and makes new scalars and vectors, one after the other, by four instructions. The given ones count as earlier in all of them:

- *inside the units:* the entry of the new vector at the unit $j$ is a function of the entries of earlier vectors at $j$ and of earlier scalars. The function can be a different one for each unit;
- *scalars:* the new scalar is a function of earlier scalars;
- *sum:* the new scalar is $\sum_jq_jv_j$ for an earlier vector $v$;
- *product:* the new vector is $A\cdot g$ or $A^\top\cdot u$ for a given matrix $A$ and an earlier vector.

Let $N_0$ be the number of sums, and let $\mu_A$ and $\nu_A$ be the numbers of products with $A$ and with its transpose.

**1. Every program has a narrow twin.** For every run of a program there are a set of at most

$$N_0+\sum_A\bigl(\mu_A\nu_A+\mu_A+\nu_A\bigr)\tag{1}$$

units, new weights $q'_j>0$ for them, and new matrices $A'$ between them, with the following property. The same program on these units, with the same given scalars and with the entries of the given vectors at these units, has in every instruction the same scalar, or a vector with the same entries at these units. A factor that depends on the number of units, such as $\frac1m$ in a mean, is a given scalar here and keeps its value. If the program contains $N$ sums and products, (1) is at most $N+\frac14N^2$.

If (1) is replaced by $N_0+\sum_A(\mu_A+\nu_A)(\mu_A+\nu_A+1)$, the new matrices can be chosen such that each singular value of $A'$ is at most that of $A$. Here the singular values are those for the inner products $\langle\cdot,\cdot\rangle$ with the weights of the wide and of the narrow network.

**2. Training with SGD.** Let a network with $L\ge2$ layers, any widths, $c$ outputs and any activation be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]], if wanted with weight decay and with momentum whose buffers start at zero, with any batches, any loss and any learning rates for each layer and step. Let $D$ be the number of examples that the run processes, counted with repetition. Let the network be applied $P$ further times, to any inputs, during the run or at the end. Then there is a network of the same depth with at most

$$(L-2)\bigl(2D^2+D+2PD+P\bigr)+c\,(D+P)\tag{2}$$

hidden units in all layers together that gives the same predictions on every batch at its step and in all further applications, if it is trained by the same rule with the same batches and learning rates. On other inputs the two networks differ in general. If the rule or the network contain factors that depend on the width, the narrow network keeps the values of the wide one. In detail:

- each unit $j$ of the narrow network is a unit of the wide one together with a number $\kappa_j>0$. Its weights from the input, its bias and its weights to the output start at $\kappa_j$ times those of this unit and stay at $\kappa_j$ times those of this unit during the whole run. Its input is always $\kappa_j$ times the input of this unit. The biases of the outputs are the same in both networks;
- its activation is $\kappa_j\,\varphi(\cdot/\kappa_j)$. For the ReLU and every other activation with $\varphi(\kappa h)=\kappa\,\varphi(h)$ for $\kappa>0$, this is $\varphi$ itself, and the narrow network is an ordinary network of the same form;
- only the matrices between two hidden layers are new at the start. With two layers there are none, and at most $cD$ units are needed for the run;
- with $(L-2)\bigl((2D+P)(2D+P+1)\bigr)+c(D+P)$ units, all singular values of these matrices are at most those of the matrices of the wide network, at the start and after each step.

*Other architectures.* Let the forward pass of a network be a program with differentiable functions. For the ReLU the derivative at zero is any fixed number. Numbers in it that come from a width, such as the number of units in a normalization or the factor of the attention scores, are given scalars and stay those of the wide network. Then there is a narrow network that does the same run, trained by the same rule with the same batches and learning rates. The matrices are new as in part 1. They and all vectors at the units, also the trained ones, are multiplied by the $\kappa_j$ as above, a function $\psi_j$ inside the units becomes $\kappa_j\psi_j(\cdot/\kappa_j)$, and a sum of $\psi_j(v_j)$ becomes one of $\kappa_j^2\psi_j(v_j/\kappa_j)$. So the form of the network stays the same if the functions inside the units are homogeneous of degree one in the vectors, and the functions that are summed are homogeneous of degree two. This is so for the ReLU, for sums of signals, for attention scores and for a normalization by the root mean square. It is not so for a mean over units, for the product of a signal and a trained gain, and for gated units.

Let $D$ now be the number of times a hidden matrix is used in the run: the processed pairs of a sequence and a time in a recurrent network, or the processed tokens in a transformer. Without further applications, the units of all kinds together are at most

- $2D^2+D+cD$ for a recurrent network with one matrix between its units;
- $L\bigl((6k+5)D^2+(2k+11+2kT)D\bigr)+(c+4)D$ for a transformer with $L$ blocks and $k$ heads in each, on sequences of $T$ tokens, with a hidden layer after the attention and a layer normalization before both and before the output. This counts the units of the stream, of the queries and keys and of the values of each head, and the hidden units. Trained gains and biases do not change the bound.

**3. Infinite width.** Let the same program run on networks whose widths grow, with weights $q_j$ that add up to one in each kind, such as $q_j=\frac1m$. Let the given scalars converge, let the operator norms of the matrices for the inner products $\langle\cdot,\cdot\rangle$ stay bounded, and let the squares of the entries of each vector be uniformly integrable, those of the given vectors and those of all vectors that the program makes:

$$\sup\sum_{j:\,\lvert v_j\rvert>\rho}q_jv_j^2\to0\quad\text{for }\rho\to\infty,\tag{3}$$

where the supremum is over the networks. Let the functions in the instructions be the same for all units and networks, and defined and continuous for all values of their arguments, among them $\varphi'$ and the derivative of the loss. Then every limit point of the list of all scalars of the run is the list of scalars of the same program on a finite network with at most (1) units. This network has weights $q'_j>0$, which need not add up to one, and its own given vectors and matrices.

So let the predictions on the batches of a finite number of steps, and in finitely many further applications, converge under these conditions to an infinite-width limit. Then a finite network with weights on its units has exactly these limits as its predictions, if it is trained by the same rule. Where do the conditions hold? In the first two cases below the learning rates contain the width such that one step changes a weight of the unit $j$ by a fixed number times the derivative for the inner products with $q_j=\frac1m$, and the entry $A_{kj}$ by a fixed number times the product of the derivative at $k$ and the activation at $j$. So the learning rates in the program do not depend on the width.

- In the [[Mean-field limit (definition)|mean-field limit]] of two layers there is no matrix. Let the starting weights of the units be independent draws from a distribution with all moments, and let $\varphi$ and $\varphi'$ be continuous and grow at most like a power, and let the derivative of the loss be continuous. Then the conditions hold with probability one.
- In the [[Maximal update parametrization (definition)|maximal update parametrization]] $A$ is $m$ times a matrix with independent normal entries of the variance $\frac1m$. Its operator norm for the inner products with $q_j=\frac1m$ stays bounded. Condition (3) is an assumption there.
- For the ReLU $\varphi'$ is not continuous. The statement holds for it if in the limit no positive part of the units has the input zero on a processed example.
- The limit in which the [[Neural tangent kernel]] stays constant is not covered. There the factor $\sqrt m$ in front of the sum for the output does not converge.

```figure
id: size-of-the-narrow-twin
title: The network that repeats the run does not grow with the wide one
about: Two hidden layers with the ReLU are trained for 6 steps with 2 examples each and are then applied to 5 further inputs. Dots: the number of units in both hidden layers of the narrow network that has the same predictions on all batches and on the further inputs, up to rounding errors of 2·10⁻¹⁵. The line at 430 is the bound of part 1 for this program. Formula (2) gives 442, because it also counts the pairs of examples in the same step. The other line is the number of units of the wide network.
x: width of each hidden layer | 0 .. 2000
y: hidden units | 0 .. 2000
series: wide network | 2 * x
series: bound | 430
series: narrow twin | if(abs(x - 500) < 40, 409, if(abs(x - 1000) < 40, 420, if(abs(x - 2000) < 40, 420, nan))) | dots
```

> [!notation]
> - $q_j$ — the weight of the unit $j$ in sums over units. It is one in an ordinary network. $q'_j$ is the one in the narrow network.
> - $v$ — a vector: a number for each unit of one kind.
> - $u$ — a vector that the transpose of a matrix is applied to. In part 2 it contains the derivatives of the loss with respect to the inputs of the units.
> - $g$ — a vector that a matrix is applied to. In part 2 it contains the activations.
> - $h$ — the result of this product. In part 2 it contains the inputs of the units.
> - $A$ — a given matrix from one kind of units to another. $A^\top$ is its transpose for the inner products with the weights, and $A'$ the matrix in the narrow network.
> - $N_0$ — the number of sums over units in the program.
> - $\mu_A$ — the number of products with $A$.
> - $\nu_A$ — the number of products with its transpose.
> - $N$ — the number of all sums and products.
> - $c$ — the number of outputs.
> - $D$ — the number of processed examples, or of uses of a hidden matrix.
> - $P$ — the number of further applications of the network.
> - $\kappa_j$ — the number by which the unit $j$ of the narrow network is multiplied. $\kappa$ alone is any positive number.
> - $T$ — the number of tokens in a sequence.
> - $\rho$ — a bound on the entries of a vector.

## Proof

**A lemma on few units.** Give every unit $j$ a list $Z_j$ of $M$ numbers and let $\bar Z=\sum_jq_jZ_j$. *For every finite set $\mathcal{R}$ of units there are weights $q'_j\ge0$ with $\sum_jq'_jZ_j=\bar Z$ that are positive on $\mathcal{R}$ and at most $M$ other units.*

Let $0<\varepsilon<q_j$ for all $j$ in $\mathcal{R}$. The point $\bar Z-\varepsilon\sum_{j\in\mathcal{R}}Z_j$ is a sum of the $Z_j$ with weights that are not negative. By Carathéodory's theorem for cones it is also a sum of at most $M$ of them with such weights. Add $\varepsilon$ to the weights on $\mathcal{R}$.

**A lemma on the new matrix.** Let $\mathcal{S}$ and $\mathcal{S}'$ be finite sets of units with weights $q'>0$. Let finitely many vectors $g^s$ on $\mathcal{S}$ and $h^s$ on $\mathcal{S}'$ be given, and finitely many vectors $u^r$ on $\mathcal{S}'$ and $v^r$ on $\mathcal{S}$. *There is a matrix $A'$ with $A'\cdot g^s=h^s$ and $A'^\top\cdot u^r=v^r$ for all $s$ and $r$, if*

- *(i) every linear relation between the $g^s$ holds between the $h^s$, and every one between the $u^r$ holds between the $v^r$;*
- *(ii) $\langle u^r,h^s\rangle=\langle v^r,g^s\rangle$ for all $r$ and $s$.*

Multiply all vectors by the roots of the weights and take them as the columns of matrices $G,V,F,Q$, in the order $g,v,h,u$. With $C_{kj}=\sqrt{q'_k}A'_{kj}\sqrt{q'_j}$ the equations are $CG=F$ and $C^\top Q=V$, and (ii) says $Q^\top F=V^\top G$. With the pseudoinverses $G^+$ and $Q^+$ a solution is

$$C=FG^++(Q^+)^\top V^\top(I-GG^+) .\tag{4}$$

By (i) $F$ vanishes on the kernel of $G$, so $FG^+G=F$, and $(I-GG^+)G=0$. This is the first equation. In the same way $VQ^+Q=V$. So $Q^\top C=Q^\top FG^++V^\top(I-GG^+)=V^\top GG^++V^\top-V^\top GG^+=V^\top$.

**Part 1.** For a matrix $A$ let $g^s$ and $h^s=A\cdot g^s$ be the arguments and the results of its $\mu_A$ products, and $u^r$ and $v^r=A^\top\cdot u^r$ those of the $\nu_A$ products with its transpose. Then (i) and (ii) hold in the wide network.

*The numbers that are kept.* Take as $Z_j$ the following list. For each sum in the program it contains the entry at $j$ of the vector that is summed, or zero if $j$ is of another kind. For each $A$, $r$ and $s$ it contains $u^r_jh^s_j$ if $A$ leads to the kind of $j$, minus $v^r_jg^s_j$ if it starts from the kind of $j$, and the difference of both if it does both. There are $M=N_0+\sum_A\mu_A\nu_A$ numbers in the list. By (ii) those of the second type have the sum zero.

*The units.* Let $\mathcal{R}$ contain for each $A$ at most $\mu_A$ units on which the vectors $g^s$ have the same rank as on all units, and at most $\nu_A$ units on which the $u^r$ have the same rank as on all units. The first lemma gives the set $\mathcal{S}$ of the units with $q'_j>0$, and their number is at most (1). On $\mathcal{S}$ all sums of the program are the same as before, and (ii) holds with the weights $q'$. A linear relation between the entries of the $g^s$ on $\mathcal{S}$ holds on all units, because the ranks agree. So it holds between the $h^s$ on all units and therefore on $\mathcal{S}$. The same is true for $u$ and $v$. So (i) holds, and the second lemma gives $A'$.

*The run.* Go through the instructions. If all earlier scalars are the same and all earlier vectors have the same entries at $\mathcal{S}$, this is true for the next one: inside the units and for scalars because the functions have the same arguments, for sums by the choice of $q'$, and for products by the choice of $A'$.

*The second bound.* With $\sum_A(\mu_A+\nu_A)=N-N_0$ the sum of the $\mu_A\nu_A$ is at most $\frac14(N-N_0)^2$, so (1) is at most $N+\frac14N^2$.

*Singular values.* For each $A$ keep the inner products of all pairs of the $\mu_A+\nu_A$ vectors $g^s,v^r$, and of all pairs of the vectors $h^s,u^r$. These are $(\mu_A+\nu_A)(\mu_A+\nu_A+1)$ numbers, and no set $\mathcal{R}$ is needed. Let $\mathcal{U}$ be the span of the $g^s,v^r$ and $\mathcal{U}'$ that of the $h^s,u^r$ on all units. To take only the entries at $\mathcal{S}$ is a linear map $J$ on $\mathcal{U}$ and $J'$ on $\mathcal{U}'$ that keeps inner products. Let $\Pi$ and $\Pi'$ be the orthogonal projections on $\mathcal{U}$ and $\mathcal{U}'$, and let $J^\top$ be the adjoint of $J$ for these inner products, with values in $\mathcal{U}$. Put $A'=J'\Pi'AJ^\top$. As $J^\top J$ is the identity on $\mathcal{U}$, $A'Jg^s=J'\Pi'h^s=J'h^s$. The adjoint of $A'$ is $J\Pi A^\top J'^\top$, and $J\Pi A^\top u^r=J\Pi v^r=Jv^r$. So $A'$ has the right products. The maps $J'\Pi'$ and $J^\top$ have norms of at most one, so no singular value of $A'$ is larger than that of $A$.

**Part 2.** *The run is a program.* The kinds are the hidden layers, with $q_j=1$. For the processed example $s=1,\ldots,D$ let $h^{(l),s}$ be the inputs of the units of layer $l$, $g^{(l),s}=\varphi(h^{(l),s})$, and $u^{(l),s}$ the derivatives of the loss of the step with respect to $h^{(l),s}$. The columns of $W^{(1)}$, the rows of $W^{(L)}$ and the biases of the hidden units are vectors with an entry for each unit of a layer, and so are their gradients and the buffers of the momentum. They change inside the units, with factors that are scalars: the entries of the inputs and the derivatives of the loss with respect to the outputs. Each output is a sum over the last hidden layer plus a bias, which is a scalar.

There remain the $L-2$ matrices $W=W^{(l+1)}$ between two hidden layers. The gradient of a step is the sum of $u^{(l+1),s}(g^{(l),s})^\top$ over the examples $s$ of its batch. So by induction over the steps, also with weight decay and momentum, the matrix that example $s$ meets is

$$W_s=\alpha_s\,W_0-\sum_r\beta_{rs}\,u^{(l+1),r}\bigl(g^{(l),r}\bigr)^\top ,\tag{5}$$

where the sum is over the examples $r$ of earlier steps, and the numbers $\alpha_s,\beta_{rs}$ depend on the rule only. A product is therefore

$$W_sg^{(l),s}=\alpha_s\,W_0g^{(l),s}-\sum_r\beta_{rs}\,\bigl\langle g^{(l),r},g^{(l),s}\bigr\rangle\,u^{(l+1),r}:\tag{6}$$

one product with the given matrix, a sum for each earlier $r$, and an instruction inside the units. For the transpose $W_s^\top u^{(l+1),s}$ it is the same with $g$ and $u$ exchanged. The backward pass is $u^{(l),s}=\varphi'(h^{(l),s})\,W_s^\top u^{(l+1),s}$ with the entries multiplied, which happens inside the units. So the run is a program.

*Count.* A further application needs one product with each of the $L-2$ matrices, at most $D$ sums in (6) and $c$ sums for the outputs, at whatever step it takes place. So each matrix has $D+P$ products and $D$ products with the transpose. There are at most $\frac12D(D-1)$ pairs of examples $r,s$ with $r$ in an earlier step, so (6) needs at most $\frac12D(D-1)+PD$ sums, and the transposed products at most $\frac12D(D-1)$. The outputs are $c(D+P)$ sums. With (1) this is $D(D+P)+(D+P)+D+D(D-1)+PD$ for each matrix, which gives (2).

*The narrow twin as an ordinary network.* Part 1 gives units, weights $q'_j$ and matrices $W'_0$. Put $\kappa_j=\sqrt{q'_j}$. Multiply all weights of the unit $j$ from the input, its bias and its weights to the outputs by $\kappa_j$, take $\kappa_kW'_{0,kj}\kappa_j$ as the matrix, $\kappa_j\varphi(\cdot/\kappa_j)$ as the activation, and give all units the weight one. We show that this network, trained by the ordinary rule, has at every step the inputs $\kappa_jh_j$, the signals $\kappa_jg_j$ and the derivatives $\kappa_ju_j$, and weights that are related to those of the run in part 1 in the same way as at the start. Suppose this holds for the weights at some step. The input of unit $k$ is $\sum_j\kappa_kW'_{kj}\kappa_j\,\kappa_jg_j=\kappa_k\sum_jq'_jW'_{kj}g_j$ plus $\kappa_k$ times its bias. The activation gives $\kappa_k\varphi(h_k)$. The output is $\sum_j\kappa_jW^{(L)}_{aj}\,\kappa_jg_j$ for the output $a$, a sum with the weights $q'$. Backward, the derivative of the activation at $\kappa_jh_j$ is $\varphi'(h_j)$, so the derivative of the loss is $\varphi'(h_j)\sum_k\kappa_kW'_{kj}\kappa_j\,\kappa_ku_k=\kappa_ju_j$. The gradients are $\kappa_ju_j$ times the entries of the input, $\kappa_ku_k\,\kappa_jg_j$ for the matrix, and $\kappa_jg_j$ times the derivative with respect to the output. These are the ones of the run in part 1 multiplied in the same way as the weights. So the same is true after the step, with momentum and weight decay too.

The singular values of the matrix with the entries $\kappa_kW'_{kj}\kappa_j$ are those of $W'$ for the inner products with the weights $q'$. For the version with singular values all $u^{(l+1),r}$ and $g^{(l),r}$ belong to the families in part 1. The sums in (6) are inner products of two vectors of the same family. They are among the numbers that are kept, so only the $c(D+P)$ sums for the outputs are added to the $(2D+P)(2D+P+1)$ numbers for each matrix. By (5) $W'_s=J'\Pi'W_sJ^\top$ for every $s$, and the bound on the singular values holds at every step.

*Other architectures.* The backward pass of a program with differentiable functions is a program with the same kinds of instructions. Write $\bar v$ for the derivative of the loss with respect to the vector $v$, defined by $\mathrm{d}\mathcal{L}=\langle\bar v,\mathrm{d}v\rangle$. Go through the instructions from the last to the first. An instruction inside the units adds to the derivative of an argument the derivative of the result, multiplied inside the units, and to that of a scalar argument a sum over the units. A sum adds to $\bar v$ the derivative of the result at every unit. A product $h=A\cdot g$ adds $A^\top\cdot\bar h$ to $\bar g$, and its share in the gradient of $A$ is $\bar h$ times the transpose of $g$, as in (5). A product $v=A^\top\cdot u$ in the forward pass adds $A\cdot\bar v$ to $\bar u$, with the share $u$ times the transpose of $\bar v$. An instruction for scalars gives instructions for scalars. So each use of a matrix gives one product and one transposed product, and (6) holds with the uses in place of the examples.

The narrow twin becomes a network with the weight one on every unit as before. Multiply all vectors at the unit $j$ by $\kappa_j=\sqrt{q'_j}$, give the matrices the entries $\kappa_kA'_{kj}\kappa_j$, and change the functions as stated. Then every sum and every product has the right value. The derivative of the loss with respect to the new vector $\kappa_jv_j$, in the ordinary sense, is $\kappa_j\bar v_j$, because $\sum_jq'_j\bar v_j\,\mathrm{d}v_j=\sum_j\kappa_j\bar v_j\,\mathrm{d}(\kappa_jv_j)$. The gradient of the matrix has the entries $\kappa_k\bar h_k\,\kappa_jg_j$. So one step of the rule keeps all these relations.

For the count note that several matrices with the same arguments share the sums $\langle g^r,g^s\rangle$ and the units in $\mathcal{R}$ for these arguments, so each family of arguments costs at most $\frac12D(D-1)+D=\frac12D(D+1)$, and each matrix $D^2$.

- *Recurrent network.* There are one matrix and two families, which gives $D^2+D(D+1)$. Each of the $c$ outputs needs one sum at each of the $D$ uses.
- *Transformer.* A block has four matrices for each head and two for the hidden layer, so $4k+2$. The families of arguments are the two normalized inputs, the mixed values of each head and the hidden signals. The families of the transposed products are the derivatives with respect to the queries, the keys and the values of each head, with respect to the outputs of the attention and of the hidden layer, and with respect to the inputs of the hidden units. These are $k+3$ and $3k+3$, so $4k+6$ families together. A head needs at most $TD$ sums $\langle\cdot,\cdot\rangle$ of a query and a key, and at most $TD$ sums of a value and a derivative in the backward pass. The softmax acts on scalars, and mixing the values with its results happens inside the units. A layer normalization needs two sums for each vector, that of the entries and that of their squares, and two in the backward pass. There are two in each block and one at the end. Together with the $cD$ sums for the outputs this is the bound.

**Part 3.** *Units in a measure space.* Let the units of each kind be the points of a space with a finite measure, which takes the place of the weights $q_j$, and let the vectors be square integrable functions. Of the products with matrices we only ask (i) and (ii), and that the relations in (i) hold almost everywhere. Then the first claim of part 1 stays true, with finitely many units. For the proof only the first lemma and the choice of $\mathcal{R}$ have to be changed. Let $Z$ be the function with the values $Z_j$, and $\bar Z$ its integral. Choose a set $\mathcal{J}$ of units whose complement has the measure zero such that the span of the values of $Z$ on it has the least possible dimension. Take away from it the points at which an instruction inside the units fails, or one of finitely many linear relations that span those in (i). Let $\mathcal{C}$ be the convex cone that the values of $Z$ on $\mathcal{J}$ generate.

*The point $\bar Z$ is in the relative interior of $\mathcal{C}$.* If not, there is a linear function $\chi$ that separates them properly: $\chi\ge0$ on $\mathcal{C}$, $\chi(\bar Z)\le0$, and $\chi$ is not zero on all of $\mathcal{C}$ and at $\bar Z$. As $\chi(\bar Z)$ is the integral of $\chi(Z)\ge0$, both are zero, the second almost everywhere. So $\chi$ is zero at $Z_j$ for almost all $j$, and the values of $Z$ on these $j$ span a space of smaller dimension than on $\mathcal{J}$, because $\chi$ is not zero on $\mathcal{C}$. This is a contradiction.

So for every finite set $\mathcal{R}$ in $\mathcal{J}$ the point $\bar Z-\varepsilon\sum_{j\in\mathcal{R}}Z_j$ is in $\mathcal{C}$ for a small $\varepsilon>0$, and Carathéodory's theorem applies. A set $\mathcal{R}$ as in part 1 exists in $\mathcal{J}$, because a linear relation that holds on $\mathcal{J}$ holds almost everywhere.

*The limit.* For each network and each kind take the joint distribution of all vectors of this kind of the run: the measure that gives the point in $\mathbb{R}^a$ with the $a$ entries at the unit $j$ the mass $q_j$. By (3) these distributions are tight. So a subsequence of the networks, on which the scalars converge, has distributions that converge weakly. In the limit take $\mathbb{R}^a$ with the limit distribution as the space of units and the coordinates as the vectors. By (3) the integrals of the coordinates and of products of two coordinates converge. So the limit satisfies the instructions for sums, and (ii). The instructions for scalars are satisfied because the functions are continuous. For (i) let $\sum_s\gamma_sg^s=0$ almost everywhere in the limit. In the networks the integral of $(\sum_s\gamma_sh^s)^2$ is at most the square of the bound on the norms times that of $(\sum_s\gamma_sg^s)^2$. Both converge, and the second tends to zero, so $\sum_s\gamma_sh^s=0$ almost everywhere in the limit. The same is true for $u$ and $v$. For an instruction inside the units let $\psi$ be the function, $\xi$ the coordinate of the result and $\zeta$ the coordinates of the arguments, $\vartheta$ the scalars in the limit and $\vartheta'$ those of a network. Let $\omega$ be a bounded continuous function. In the networks $\xi=\psi(\zeta;\vartheta')$, so the integral of $\omega(\xi-\psi(\zeta;\vartheta))$ is that of $\omega(\psi(\zeta;\vartheta')-\psi(\zeta;\vartheta))$. It tends to $\omega(0)$, because the distributions are tight and $\psi$ is uniformly continuous on compact sets. So $\xi=\psi(\zeta;\vartheta)$ almost everywhere in the limit. Therefore the limit satisfies all that the first step of part 3 asks, and it has a narrow twin with the same scalars.

*Functions with jumps.* Let $\psi$ be continuous only on an open set that contains $(\zeta;\vartheta)$ for almost all units of the limit. Then $\omega(\xi-\psi(\zeta;\vartheta))$ is continuous at almost all points of the limit, which is enough for the convergence of its integral. A compact part of the open set has almost all of the mass of the limit, and a small neighbourhood of it has almost all of the mass of the networks. There $\psi$ is uniformly continuous, so the argument still works. For $\varphi'$ of the ReLU this open set is $\zeta\ne0$.

*The mean-field limit.* With probability one there are numbers $C_0$ and $\varpi$, the same for all networks, such that each entry of a vector of the run is at most $C_0(1+\lVert\theta_j\rVert)^\varpi$, where $\theta_j$ is the list of the starting weights of the unit $j$. This follows by induction over the instructions. For the scalars are continuous functions of means of such entries, and these means stay bounded by the law of large numbers. By this law the part of the mean of $(1+\lVert\theta_j\rVert)^{2\varpi}$ that comes from large values is small too, and this is (3).

*The maximal update parametrization.* For $q_j=\frac1m$ in both kinds the operator norm of $A$ for the inner products with these weights is the usual one of $\frac1mA$, and this stays bounded with probability one for independent normal entries of the variance $\frac1m$. $\square$

> [!notation]
> - $M$ — the number of sums that are kept.
> - $Z_j$ — the list of the $M$ numbers of the unit $j$. $\bar Z$ is their sum with the weights $q_j$. In part 3 $Z$ is the function with the values $Z_j$.
> - $\mathcal{R}$ — units that have to be kept so that the ranks stay the same.
> - $\varepsilon$ — a small positive number.
> - $\mathcal{S}$ — the units that are kept.
> - $s$ — an index over the products with a matrix, or over the processed examples.
> - $r$ — an index over the products with the transpose of a matrix, or over earlier examples.
> - $G$ — the matrix whose columns are the vectors $g^s$, multiplied by the roots of the weights.
> - $F$ — the same for the vectors $h^s$.
> - $Q$ — the same for the vectors $u^r$.
> - $V$ — the same for the vectors $v^r$.
> - $C$ — the new matrix, multiplied by the roots of the weights.
> - $\mathcal{U}$ — the span of the vectors that a matrix is applied to and of the results of its transpose.
> - $J$ — the map that takes only the entries at the units that are kept.
> - $\Pi$ — the orthogonal projection on $\mathcal{U}$.
> - $a$ — an output, and in part 3 the number of vectors of a kind.
> - $\alpha_s$ — the factor of the start in the matrix that the example $s$ meets.
> - $\beta_{rs}$ — the factor of the gradient of the example $r$ in this matrix.
> - $\bar v$ — the derivative of the loss with respect to the vector $v$.
> - $\bar h$ — the one with respect to the result $h$ of a product.
> - $\bar g$ — the one with respect to its argument $g$.
> - $\mathcal{J}$ — a set that contains almost all units.
> - $\mathcal{C}$ — the convex cone of the values of $Z$ on it.
> - $\chi$ — a linear function on the lists of $M$ numbers.
> - $\gamma_s$ — the coefficients of a linear relation.
> - $\psi$ — the function of an instruction inside the units.
> - $\xi$ — the entry of its result.
> - $\tau$ — in a remark, the learning rate times the derivative of the loss.
> - $\upsilon$ — in a remark, the length of an input with a one added to it.
> - $\zeta$ — the entries of its arguments.
> - $\vartheta$ — the scalars in its arguments.
> - $\omega$ — a bounded continuous function.
> - $C_0$, $\varpi$ — numbers that are the same for all networks.

## Remarks

- **What it means.** Take the predictions of a wide network on the examples of each step, and at the end on a list of $P$ inputs that is fixed in advance. A network of bounded size has the same ones, and the signals inside its units are those of units of the wide network up to the factors $\kappa_j$. This holds at every width and at any distance from [[Lazy training|the lazy regime]]. So the predictions of such a run never show that more units than (2) are needed. At all other inputs the two networks can differ. To keep the error on a test set, the test set has to be on the list, and by (2) each input on it costs $(L-2)(2D+1)+c$ units.
- **It is a statement about existence.** The units, their factors and the new matrices are chosen after the run of the wide network, and they depend on the data and the labels. The start of a wide network is chosen without this knowledge, and the theorem leaves open that the width is needed for that. It is related to the [[Lottery ticket hypothesis]]. With two layers the narrow network is a ticket up to one factor for each unit: a few units of the start that train by themselves with the same loss in every step. With more layers it is not a part of the start, because the matrices between the hidden layers are new.
- **The bound grows with the square of the run** if there are three or more layers. With two layers it is $c(D+P)$. For a long run (2) is far larger than the widths in practice, and then the theorem says nothing. Whether the square is needed depends on the activation: [[A narrow twin of a training run can have linearly many units with the ReLU and can need quadratically many with the hyperbolic tangent|with the hyperbolic tangent it can be necessary, and with the ReLU units in proportion to the run can be enough]].
- **Equal predictions alone can be cheaper.** Let the activation be the ReLU, let each example be used once, and let no example lie in the convex hull of those that are used before it or in the same step. Different points on a sphere are an example. Then a network with one unit for each example in each hidden layer can have any prescribed predictions in a run of SGD without weight decay. The unit of an example in the first layer has the input zero or less on all examples up to its own step but this one. The unit in each further layer has a bias below zero and gets at the start only the signal of the unit of the same example. So no gradient changes these units before their example is used, and the weights to the output can be chosen one step after the other. For such a run the theorem says nothing new about the predictions alone. New is that the units are units of the wide network with its signals.
- **With repeated examples not every list of predictions belongs to a run.** Let a network with two layers, the ReLU, one output and no bias of the output use the same example $x$ alone in two successive steps of SGD, with one learning rate for all weights and without momentum and weight decay. Let $\tau>0$ be the learning rate times the derivative of the loss at the first step, and $\upsilon=\sqrt{\lVert x\rVert^2+1}$. A unit with the input $h>0$ and the output weight $w$ contributes $wh$ to the first prediction. To the second it contributes $(w-\tau h)(h-\tau w\upsilon^2)=(1+\tau^2\upsilon^2)wh-\tau(h^2+w^2\upsilon^2)$ or zero, and both are at most $(1-\tau\upsilon)^2wh$ in the cases in which they occur. So the second prediction is at most $(1-\tau\upsilon)^2$ times the first, at every width. The theorem says that all lists of predictions that belong to runs of wide networks belong to runs of networks with (2) units.
- **What is not covered.** The proof needs updates of the hidden matrices that are short sums of products of two vectors of units. [[Adam]] divides each entry of a hidden matrix by its own number, and its updates are not of this form. For such rules [[With Adam too a training run at any width is repeated exactly by a network whose size depends only on the run|another proof]] gives a narrow network whose units have fixed multipliers. Here Adam is covered for all weights that belong to one unit, such as the weights from the input, biases and embeddings, if there are no hidden matrices or if these are trained by SGD. The learning rate and the small constant in the denominator are then multiplied by $\kappa_j$ for the weights of the unit $j$. A weight decay that is not a part of the gradient is divided by $\kappa_j$.
- **Experiment.** Networks with two hidden layers of $500$, $1000$ and $2000$ units each with the ReLU, a recurrent network with $1000$ units and the hyperbolic tangent, and a transformer with $1800$ units, the ReLU and normalizations by the root mean square were trained by SGD with momentum and weight decay for $4$ or $6$ steps. The training changes their predictions by up to $0.7$, $0.3$ and $1.1$. The narrow twins have $409$ to $420$, $472$ and $627$ units in all. They got nothing from the wide run but their start, and were trained by the same program with the same learning rates. All predictions agree up to $5\cdot10^{-15}$. The twins with two hidden layers are ordinary networks. In the recurrent twin each unit has its own activation $\kappa_j\tanh(\cdot/\kappa_j)$, and the transformer twin divides by the number of units of the wide network in its normalizations and keeps its factor in the attention scores. For a scale, one random network of the size of each twin, with learning rates for its own width, differs from the wide one by $0.07$ to $0.21$.

## What is known

- **Two layers.** The closest earlier statements are for two layers. [[guo2026how]] prove that positive multiples of a few original units repeat full-batch gradient descent on the squared loss exactly, for the ReLU without biases (Proposition B.5). Their count does not contain the number of steps, but the number of units that change their activation pattern in the run. In [[wang2026universal]] a small subset of the units with fixed weights, whose gradients are divided by these weights, has a prediction after training that differs from that of the wide network by an error that vanishes with the width (Theorem 5). This assumes that the prediction after training is an analytic function of the start, of a certain form. The authors call the size that deep networks need an open question.
- **Quadratic and linear models.** [[ziyin2026neural]] prove that SGD on a quadratic form in the units has the same outputs on the training inputs as SGD on a form of a bounded width, with a rescaled matrix and learning rate (Theorem 3). They state the same for stacked forms, with widths that depend on the run, and give no separate proof (Theorem 15). For one hidden layer and a linear activation [[yang2021feature]] show that the infinite-width limit in the maximal update parametrization is the training of a finite linear network (Section 6.1). For deep linear networks with whitened inputs and a scaled orthogonal start, gradient descent stays in fixed blocks whose size is set by the rank of the correlation of inputs and targets, and not by the number of steps ([[yaras2023law]], Theorem 1).
- **The square of the number of examples.** For minima with weight decay, $n$ examples and homogeneous activations, Carathéodory's theorem gives widths of the order $n^2$ in deep networks ([[jacot2022feature]], Proposition 7; [[shenouda2024variation]], Theorem 10). These are statements about a minimum and not about the run that leads to it.
- **Formulas (5) and (6) are known.** A linear layer that is trained by gradient descent is its start plus the recorded error signals, weighted with inner products of the recorded inputs ([[irie2022dual]], Corollary 1, where the idea is traced back to Aizerman et al., 1964). That a run of SGD consists of products with the first matrices, functions inside the units and averages over units is the basis of the limits in [[yang2021feature]] (Section 7).
- **Existence alone is weak.** For each efficient learning algorithm there is a network of polynomial size with a designed start that SGD trains to nearly the same accuracy ([[abbe2020polytime]], Theorem 1). Here the start is made of units of the wide network, and the run is the same.
- **The converse direction.** A unit can be split into several with the factors $c_i$, $\sum_ic_i^2=1$. This turns the gradient flow of a narrow homogeneous network into that of a wide one with a special start ([[zhang2025embedding]], Theorem 5.2). Here the wide network has any start.
- **The tools are old.** That finitely many integrals are reproduced by as many points with positive weights is the theorem of Tchakaloff, in the general form of [[bayer2006proof]]. The two equations for the new matrix and formula (4) are as in [[wang2025comprehensive]], where they are traced back to Penrose. For the largest singular value alone, the existence of the new matrix follows from a theorem that [[tarcsay2020operators]] attribute to Yamada and that contains the strong theorem of Parrott (Corollary 3.2). In mechanics, reduced models choose a few integration points with positive weights that reproduce, up to a tolerance, the sums over all points in the training states ([[hernandez2026dimensional]]), and a reduced model that repeats the simulation that it was made from is called consistent ([[carlberg2013gnat]], Section 3).
- **What is new here**, as far as we could find: that the run itself is repeated exactly in networks with several hidden matrices, for every activation, any batches and momentum, with a count that contains neither the width nor the input dimension; the same for recurrent networks and transformers; and that a finite network has exactly the predictions of an infinite-width limit over finitely many steps. The search covered machine learning, numerical integration and the reduction of models, and it can have missed something.
