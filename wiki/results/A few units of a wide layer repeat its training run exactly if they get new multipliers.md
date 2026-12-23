---
type: result
summary: "In a wide layer a few units with new multipliers repeat the whole training run exactly. Their number is at most that of the processed examples times that of the outputs. With more units the part also has nearly the same function."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: part-of-a-wide-two-layer-network
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
independent-of: [data, target, objective, initialization, regime]
about: ["[[Lottery ticket hypothesis]]", "[[Overparameterization]]", "[[Mean-field limit]]", "[[Infinite-width limits]]"]
review: draft
---

[[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run|A narrow network can repeat the training run of any wide one]]. In deep networks the construction there needs new matrices between the hidden layers. In a single wide layer there are no such matrices, and more is true. The narrow layer is a part of the wide one, in which each unit has a new multiplier. Its size grows only in proportion to the number of processed examples. A larger part also has nearly the same function. Its mean square error over a distribution of inputs falls in proportion to one over the number of further units. And the units need not be chosen with care if there are enough of them: a random set of $3cD/\alpha$ units is very likely to contain a part that repeats the run, where $D$ is the number of processed examples and $c$ that of the outputs. The number $\alpha\le1$ is small if the run depends on rare units. The same holds for a wide layer inside a larger network, such as a hidden layer of a transformer.

**A wide layer.** The units $j=1,\ldots,m$ have weights $\theta_j$ and fixed multipliers $q_j>0$. The network computes

$$f(x)=\sum_{j=1}^mq_j\,g(x;\theta_j)\in\mathbb{R}^c .\tag{1}$$

An example is $g(x;\theta_j)=a_j\,\varphi(w_j^\top x+b_j)$ with the weights $\theta_j=(a_j,w_j,b_j)$. For each processed example $x$ the unit $j$ gets the gradient $\nabla_\theta\langle\delta,g(x;\theta_j)\rangle$, where $\delta$ is the derivative of the loss with respect to the prediction $f(x)$. All units are changed by the same rule, which uses the unit's own weights and all its gradients so far. This can be [[Stochastic gradient descent (definition)|SGD]] with any batches, momentum and weight decay, or [[Adam]]. The factor $q_j$ is not a part of this gradient, and neither is $q'_j$ in a part. So for SGD and $q_j=\frac1m$ the learning rates of the usual rule are $m$ times those here, as in the [[Mean-field limit (definition)|mean-field limit]], and the usual weight decay is $\frac1m$ times the one here if it is added to the gradient. For Adam the learning rates are the same, because Adam divides by the size of the gradients, and the small constant in its denominator is $\frac1m$ times as large in the usual rule. Batches and learning rates may depend on the earlier predictions.

A *part* of the network is a set of some of its units, which start with the same weights $\theta_j$ and have new multipliers $q'_j>0$. It is trained by the same rule. Let $D$ be the number of examples that the run processes, counted with repetition. The part *repeats the run* if it has the same prediction for every example of every batch, and if each of its units has the same weights at every step as in the whole network.

**1. A small part repeats the run.** There is a part with at most $cD$ units that repeats the run. For given numbers $\omega_j\ge0$ it can be chosen such that $\sum_jq'_j\omega_j\le\sum_jq_j\omega_j$.

*Ordinary networks.* Let $g(x;\kappa\theta)=\kappa^2g(x;\theta)$ for all $\kappa>0$, let $\nabla_\theta g(x;\kappa\theta)=\kappa\nabla_\theta g(x;\theta)$, and let all $q_j$ be one. This is so for the ReLU with biases. Then the network that has the units of the part, starts with the weights $\sqrt{q'_j}\,\theta_j$ and has no multipliers has the same predictions in the run, if it is trained by SGD with the same batches, learning rates, momentum and weight decay. Its weights are $\sqrt{q'_j}$ times those of the whole network at every step. The squared norm of all its weights at the start can be made at most that of the whole network.

**2. A larger part also has nearly the same function.** Let $\mathcal{D}$ be a distribution of inputs for which the norms in (2) are finite, and let

$$\Sigma=\sum_jq_j\lVert g(\cdot;\theta_j)\rVert ,\tag{2}$$

with the weights at the end of the run and the norm $\lVert\psi\rVert^2=\mathbb{E}_{x\sim\mathcal{D}}\lVert\psi(x)\rVert^2$. For every whole number $N\ge1$ there is a part with at most $N+2cD$ units that repeats the run, and whose function at the end has a distance of at most

$$\Sigma\,\sqrt{\frac2N}\tag{3}$$

from that of the whole network in this norm.

**3. A random part is good enough.** Let $V_j\in\mathbb{R}^{cD}$ be the list of the values $g(x;\theta_j)$ of the unit $j$ for all processed examples, each at its step. Draw $k$ units independently, the unit $j$ with the probability $q_j/\sum_iq_i$. Let $\alpha$ be the largest number such that for every linear function $\chi\ne0$ on $\mathbb{R}^{cD}$

$$\chi(V_j)\ge\mathbb{E}\,\chi(V_j)\tag{4}$$

holds with a probability of at least $\alpha$. Then $\alpha>0$. If

$$k\ge\frac{3cD}\alpha,\tag{5}$$

then with a probability larger than $1-2^{-cD}$ there are multipliers with which units among the $k$ drawn ones repeat the run. If the distribution of $V_j$ is symmetric around its mean, then $\alpha\ge\frac12$, and $6cD$ units are enough.

**4. A wide layer inside a network.** Let a network with any other layers contain the layer $h=\sum_jq_j\,g(u;\theta_j)\in\mathbb{R}^{s}$ of an input $u\in\mathbb{R}^r$. Let the run use it $T$ times, where each token of each processed sequence counts. Let the rest of the network see the units of this layer only through $h$ and, in the backward pass, through the derivative of the loss with respect to $u$, and let the rule for the other weights use only these weights and their gradients. Then 1, 2 and 3 hold with $(r+s)T$ in place of $cD$, where the rest of the network stays the same: it has the same weights at every step as in the run with the whole layer. In 2 the function is that of the layer, $u\mapsto\sum_jq_j\,g(u;\theta_j)$, and $\mathcal{D}$ is a distribution of its inputs $u$. All this holds for several such layers at the same time, each with its own lists and its own $\alpha$. In 3 the probabilities of failure of the layers add up.

So a hidden layer in a block of a transformer, with input and output of the dimension $r$, can be replaced by a part of itself with at most $2rT$ units for a run on $T$ tokens.

**5. In general $cD$ units are needed.** Let $g(x;\theta_j)=a_j\,\varphi(w_j^\top x+b_j)$ with a real-analytic activation $\varphi$ that is not a polynomial. Let the derivative of the loss be a real-analytic function of the prediction, let the $D$ processed inputs be different, and let the rule be SGD, if wanted with momentum, with the learning rate $\eta$ in all steps. If the layer has at least $cD$ units, then for almost all starting weights and learning rates $\eta$ every part that repeats the run has at least $cD$ units. The ReLU is not real-analytic, and for it this can fail. If all units are zero on one processed example, this example needs no unit.

**Infinite width.** Statements 1 and 3 also hold if the wide layer has infinitely many units. Then the starting weights of the units have a probability distribution, the sum in (1) is $q\,\mathbb{E}\,g(x;\theta)$ with one number $q>0$, and the units in 3 are independent draws from this distribution. We only need that the expectations in the run exist. In statement 1 the costs are the values $\omega(\theta)\ge0$ of a function of the starting weights with a finite expectation, and $q\,\mathbb{E}\,\omega(\theta)$ takes the place of $\sum_jq_j\omega_j$. So for a run on $D$ processed examples in the mean-field limit there is a finite network of at most $cD$ units that has exactly the predictions of the infinitely wide one for all these examples, each at its step. On other inputs the two networks can differ.

```figure
id: random-parts-that-repeat-a-run
title: In this run most random parts with three times cD units can repeat the training
about: How often a random part of a wide layer can repeat its training run exactly if it gets the right multipliers. Dots: a two-layer ReLU network with 3000 units and one output, trained on 20 examples in 10 steps, so cD = 20. Each dot is the share of 400 random parts. Curve: the probability of at least 20 heads in k tosses of a fair coin. By Wendel's formula this is the share for lists that are symmetric around zero, if the list of the predictions does not depend on the drawn units. Of the run it contains only the number cD.
x: units *k* in the random part | 20 .. 80
y: share of the parts that can repeat the run | 0 .. 1
let: k = floor(x)
series: symmetric lists | 1 - sum(i, 0, 19, gamma(k + 1) / (gamma(i + 1) * gamma(k - i + 1))) / 2^k
series: random parts | if(abs(x - 26) < 1, 0, if(abs(x - 32) < 1, 0.0625, if(abs(x - 38) < 1, 0.24, if(abs(x - 44) < 1, 0.475, if(abs(x - 50) < 1, 0.703, if(abs(x - 56) < 1, 0.858, if(abs(x - 62) < 1, 0.96, if(abs(x - 68) < 1, 0.985, if(abs(x - 74) < 1, 0.98, nan))))))))) | dots
```

> [!notation]
> - $g(x;\theta_j)$ — the function of the unit $j$, without its multiplier.
> - $c$ — the number of outputs.
> - $q_j$ — the multiplier of the unit $j$ in the wide layer. $q'_j$ is the one in the part.
> - $\delta$ — the derivative of the loss with respect to a prediction.
> - $D$ — the number of processed examples.
> - $\omega_j$ — given costs of the units.
> - $\kappa$ — any positive factor.
> - $N$ — a whole number that sets the size of the part and its accuracy on all inputs.
> - $V_j$ — the list of the $cD$ values of the unit $j$ in the run.
> - $\alpha$ — the largest lower bound for the probability of (4). It is the Tukey depth of the mean of $V_j$.
> - $\chi$ — a linear function.
> - $h$ — the output of a wide layer inside a network.
> - $u$ — its input.
> - $r$ — the dimension of the input.
> - $s$ — the dimension of the output.
> - $a_j$ — the weights of the unit $j$ to the output.
> - $T$ — the number of times that this layer is used in the run.

## Proof

**1.** Let $\bar V=\sum_jq_jV_j$. This is the list of all predictions of the run. Consider the set of all lists of numbers $q'_j\ge0$ with $\sum_jq'_jV_j=\bar V$. It is a polyhedron that contains no line, and $q$ belongs to it. So the linear function $\sum_jq'_j\omega_j\ge0$ has its least value on it at a vertex. At a vertex the $V_j$ with $q'_j>0$ are linearly independent, so there are at most $cD$ of them. These units are the part.

*The part repeats the run.* We go through the steps. Suppose that in all earlier steps the part had the same predictions as the whole network and its units had the same weights. Then it has the same batch and learning rate in this step. Its units also got the same gradients so far, because a gradient depends only on the example, on the weights of the unit at that step and on $\delta$, and $\delta$ depends only on the predictions. So the units have the same weights as in the whole network. The prediction for an example of this step is therefore $\sum_jq'_jg(x;\theta_j)$ with these weights. This is an entry of $\sum_jq'_jV_j=\bar V$, so it is that of the whole network.

*Ordinary networks.* Let the weights and buffers of the unit $j$ in the new network be $\sqrt{q'_j}$ times those of the unit in the part. This holds at the start. Then the unit contributes $g(x;\sqrt{q'_j}\,\theta_j)=q'_jg(x;\theta_j)$, so the predictions are those of the part. The gradient of the unit is $\sqrt{q'_j}$ times that in the part. As SGD with momentum and weight decay is linear in weights, buffers and gradients, the relation holds after the step. For the norm take $\omega_j=\lVert\theta_j\rVert^2$ at the start.

**2.** Let $\psi_j$ be the function $g(\cdot;\theta_j)$ of the unit $j$ at the end of the run. If $\Sigma=0$, all $\psi_j$ have the norm zero and statement 1 is enough. Otherwise let $0<\varepsilon\le1$ and

$$\tau_j=\frac1{1+\varepsilon}\Bigl(\frac{\lVert\psi_j\rVert}\Sigma+\frac\varepsilon{m\,q_j}\Bigr),\qquad \beta_j=q_j\tau_j ,\qquad C=(1+\varepsilon)\,\Sigma .\tag{6}$$

Then $\beta_j>0$, $\sum_j\beta_j=1$ and $\lVert\psi_j/\tau_j\rVert\le C$. We look for new masses $\beta'_j\ge0$ with

$$\sum_j\beta'_j=1,\qquad\sum_j\beta'_j\,\frac{V_j}{\tau_j}=\bar V .\tag{7}$$

These are $\nu=cD+1$ linear conditions, and $\beta'=\beta$ satisfies them. The part has the multipliers $q'_j=\beta'_j/\tau_j$. By (7) and the proof of 1 it repeats the run. Its function differs from that of the whole network by $\Delta(\beta')=\sum_j(\beta'_j-\beta_j)\,\psi_j/\tau_j$.

*Fewer and fewer free units.* Give the unit $j$ the limit $\max(\beta_j,\frac1N)$, and call it *free* if $0<\beta'_j$ and $\beta'_j$ is below the limit. We start with $\beta'=\beta$. Then the free units are those with $\beta_j<\frac1N$, and their limit is $\frac1N$. The others will not be changed. As long as there are $F\ge2\nu$ free units, we change $\beta'$ on these as follows. Let $\mathcal{Z}$ be the space of all changes $z$ of the free masses that keep (7). Its dimension is at least $F-\nu\ge\frac F2$. For an orthonormal basis of $\mathcal{Z}$ the sum of $\lVert\sum_jz_j\psi_j/\tau_j\rVert^2$ over the basis is at most the same sum over an orthonormal basis of all changes of the free masses. That sum does not depend on the basis. For the changes of one mass alone it is the sum of $\lVert\psi_j/\tau_j\rVert^2$ over the free units, which is at most $F\,C^2$. So there is a $z$ in $\mathcal{Z}$ with

$$\sum_jz_j^2=1,\qquad\Bigl\lVert\sum_jz_j\,\frac{\psi_j}{\tau_j}\Bigr\rVert^2\le2C^2 .\tag{8}$$

As the $z_j$ add up to zero, some are positive and some are negative. So on the way from $\beta'$ in the direction $z$, and also in the direction $-z$, some free unit reaches zero or its limit, and there we stop. The function

$$E(\beta')=\lVert\Delta(\beta')\rVert^2-2C^2\sum_j\beta_j'^2\tag{9}$$

is quadratic on this line, and by (8) the coefficient of the square is not positive. So in one of the two directions $E$ does not grow. We take this one. The number of free units falls, and no new ones appear.

*The end.* At the end there are at most $2\nu-1=2cD+1$ free units, and $E(\beta')\le E(\beta)=-2C^2\sum_j\beta_j^2$. Units with $\beta_j\ge\frac1N$ still have $\beta'_j=\beta_j$. The others have $\beta'_j\le\frac1N$, so $\beta_j'^2\le\frac1N\beta'_j$. Therefore

$$\lVert\Delta(\beta')\rVert^2\le2C^2\sum_j\bigl(\beta_j'^2-\beta_j^2\bigr)\le\frac{2C^2}N .\tag{10}$$

The units with $\beta'_j>0$ that are not free have $\beta'_j\ge\frac1N$. As all masses add up to one, there are at most $N$ of them, and at most $N-1$ if there is a free unit, because $N$ is a whole number. So the part has at most $N+2cD$ units.

*The number ε.* The distance is at most $(1+\varepsilon)\,\Sigma\sqrt{2/N}$ for each $\varepsilon$. There are finitely many sets of units. So one set $\mathcal{S}$ with at most $N+2cD$ units belongs to a sequence of $\varepsilon$ that tends to zero. The functions $\sum_{j\in\mathcal{S}}q'_j\psi_j$ with $q'_j\ge0$ and $\sum_{j\in\mathcal{S}}q'_jV_j=\bar V$ are the image of a polyhedron under a linear map, so they form a closed set in a space of finite dimension. Hence one of them has the least distance from the function of the whole network, and this is at most (3).

**3.** Let $\bar v$ be the mean of $V_j$ for the random unit $j$. By [[hayakawa2023estimating]] (Theorem 14) the mean lies in the convex hull of the lists of $k$ independent units with a probability larger than $1-2^{-cD}$, if $k\ge3cD/\alpha$. Then $\bar v=\sum_j\beta_jV_j$ with numbers $\beta_j\ge0$ on the drawn units that add up to one. As $\bar V=\bar v\sum_iq_i$, the multipliers $q'_j=\beta_j\sum_iq_i$ satisfy $\sum_jq'_jV_j=\bar V$, and the units with $q'_j>0$ repeat the run as in 1.

*α is positive.* Let $\mathcal{E}$ be the smallest subspace that contains $V_j-\bar v$ with probability one. For a linear function $\chi$ of norm one on $\mathcal{E}$ the number $\chi(V_j-\bar v)$ has the mean zero. The probability that it is zero is less than one, because otherwise a smaller subspace than $\mathcal{E}$ would do. So it is positive with a positive probability. This probability is lower semicontinuous in $\chi$, because the set in question is open. So it has a positive least value on the unit sphere. Every other $\chi\neq0$ has the same probabilities as its restriction to $\mathcal{E}$ if this is not zero, and otherwise (4) holds with probability one.

*Symmetric lists.* The probabilities of $\chi(V_j-\bar v)\ge0$ and of $\chi(V_j-\bar v)\le0$ are the same and add up to at least one.

**4.** Let $\rho$ be the derivative of the loss with respect to $h$ for one use of the layer. The derivative with respect to $u$ gets from the layer the contribution $\sum_jq_j\,(\partial_ug(u;\theta_j))^\top\rho$. Let $V_j$ be the list of the $s$ entries of $g(u;\theta_j)$ and of the $r$ entries of $(\partial_ug(u;\theta_j))^\top\rho$ for all uses. These are $(r+s)T$ numbers. Choose the units and multipliers as in 1, 2 or 3, so that $\sum_jq'_jV_j=\sum_jq_jV_j$. The proof of 2 uses of the lists only their length, so it holds here with $\nu=(r+s)T+1$. Now go through the computation of the run, step by step, in each step first forward and then backward. If all weights outside of the layer and those of the kept units are the same at the start of a step, then all $u$ and $h$ of the forward pass are the same one after the other, then the losses, and then all $\rho$ and all derivatives with respect to $u$ in the backward pass. So all gradients outside of the layer are the same, and so are those of each kept unit, $\nabla_\theta\langle\rho,g(u;\theta_j)\rangle$. Hence the weights are the same after the step. With several layers each has its own lists, and the argument is the same.

The form of ordinary networks also holds here if $\partial_ug(u;\kappa\theta)=\kappa^2\,\partial_ug(u;\theta)$ for all $\kappa>0$, as for the ReLU. Then the unit with the weights $\sqrt{q'_j}\,\theta_j$ gives $q'_j\,(\partial_ug(u;\theta_j))^\top\rho$ to the derivative with respect to $u$, as in the part. Gated units are not of this form. There the multipliers stay.

**5.** All weights and predictions of the run are real-analytic functions of the starting weights and of $\eta$. A part that repeats the run satisfies $\sum_jq'_jV_j=\bar V$. So if it has fewer than $cD$ units, $\bar V$ is in the span of the lists $V_j$ of some $cD-1$ units. For a set of $cD-1$ units consider the determinant of their lists and $\bar V$. It is an analytic function of the starting weights and $\eta$. If it is not zero everywhere, it is zero only on a set of measure zero, and there are finitely many such sets of units. So it is enough to find one point at which it is not zero. Let $\eta=0$. Then $V_j$ consists of the products of the entries of $a_j$ and the numbers $\varphi(w_j^\top x+b_j)$ for the $D$ inputs. By [[pinkus1999approximation]] (Theorem 5.1) there are $D$ pairs $(w,b)$ for which the lists of the $D$ numbers $\varphi(w^\top x+b)$ are linearly independent. Together with the unit vectors as $a$ they give $cD$ linearly independent lists. Give these to the $cD-1$ units and to one more unit, and let $a_j$ be zero for all others. Then $\bar V$ is the sum of the $cD$ lists with the factors $q_j>0$, so the determinant is not zero.

**Infinite width.** The point $\bar v$ is the expectation of the list $V$ over the units. *It lies in the convex hull of the values of $V$, also if a set of units of probability zero is left out.* We show this by induction over the dimension of the space of the lists. In dimension zero it is clear. If $\bar v$ is not in this convex set, there is a linear function $\chi\ne0$ with $\chi(V)\ge\chi(\bar v)$ on it. As the expectation of $\chi(V)-\chi(\bar v)$ is zero, $\chi(V)=\chi(\bar v)$ with probability one. So the remaining lists are in a hyperplane, where the claim holds by induction.

We use this for the longer lists $(V,\omega)$. So there are finitely many units and multipliers $q'_j>0$ with $\sum_jq'_jV_j=q\bar v$ and $\sum_jq'_j\,\omega(\theta_j)=q\,\mathbb{E}\,\omega(\theta)$. For these units go to a vertex as in the proof of 1. Then at most $cD$ units are left, and the cost has not grown. The rest of the proof of 1 does not change. In the proof of 3 nothing changes, because the theorem that is used there holds for every distribution with a mean.

> [!notation]
> - $\bar V$ — the list of all predictions, $\sum_jq_jV_j$.
> - $\psi_j$ — the function of the unit $j$ at the end of the run.
> - $\varepsilon$ — a small positive number.
> - $\tau_j$, $C$ — scales by which the functions of the units are divided, and a bound on their norms after that.
> - $\beta_j$ — the masses of the units, which add up to one. $\beta'_j$ are the new ones.
> - $\nu$ — the number $cD+1$ of linear conditions.
> - $\Delta$ — the difference of the functions of the part and of the whole network.
> - $E$ — the function that does not grow.
> - $F$ — the number of free units.
> - $z$ — a change of the free masses.
> - $\mathcal{Z}$ — the space of the changes of the free masses that keep the conditions.
> - $\mathcal{S}$ — a set of units.
> - $\bar v$ — the mean of $V_j$ for a random unit.
> - $\mathcal{E}$ — the smallest subspace that contains the differences from it.
> - $\rho$ — the derivative of the loss with respect to the output $h$ of the layer.

## Remarks

- **Many random parts can repeat this run.** The [[Lottery ticket hypothesis]] looks for a good part of a wide network. In the experiment a share of $0.96$ of the random parts with $62$ units can repeat the run, if their units get the right multipliers. This holds for the predictions in the run. On other inputs such a part can differ much from the wide network. The share also depends on the run: by statement 3 it is large if $\alpha$ is not small, and a run in which each unit is active on few examples can need many more random units. With equal multipliers a random part has another run. For random parts with $78$, $225$ and $805$ of the $3000$ units the largest error of a prediction in training is $0.95$, $0.68$ and $0.29$. This is the middle value of $9$ random parts each time. The parts of the same sizes from statement 2 are exact up to rounding errors.
- **Why about $2cD$ units.** Suppose that the lists of the $k$ units are independent draws from a distribution that is symmetric around zero, and that $\bar V$ is any fixed list. Let any at most $cD$ of these $k+1$ lists be linearly independent. Then the probability that multipliers exist is that of at least $cD$ heads in $k$ tosses of a fair coin. For multipliers exist exactly if zero is in the convex hull of the $k$ lists and $-\bar V$. (If zero is in the hull of the $k$ lists alone, sums of them with positive multipliers reach every point.) Wendel's formula, as quoted in [[hayakawa2023estimating]], gives the probability of this for $k+1$ lists with random signs. The sign of $-\bar V$ can be fixed, because a change of all signs together changes nothing. The probability is $\frac12$ at $k=2cD-1$. A wide layer has these properties only approximately. At the start of training its units are random draws. If for given $w_j$ and $b_j$ the output weight $a_j$ is as likely as $-a_j$, their lists are draws from a symmetric distribution, and for $m$ much larger than $k$ the sum $\bar V$ hardly depends on the $k$ drawn units. Training changes this, and in the figure somewhat more units are needed.
- **A random part can also fail.** Let the ReLU be zero on all processed examples for all units but one. Then the lists $V_j$ of the other units are zero, and a random part without this one unit has the prediction zero with all multipliers. If all $q_j$ are equal, $\alpha=\frac1m$ here. So the number of random units has to be large if the run depends on rare units. The chosen part of statement 1 always exists.
- **It is a statement about existence.** The right multipliers are computed from the lists $V_j$, so from the whole run of the wide layer. The theorem does not give a cheaper way to train.
- **How large is $cD$?** For a run over all $n$ examples in each of $K$ steps $D$ is $nK$. A part with $cD$ units has more weights than the run has predictions. For the usual length of training of large models $2rT$ is far larger than the widths in use, and then the theorem says nothing about them. It says something about very wide layers in short runs, and about the limits of infinite width.
- **What is not covered.** The rule must change each unit by itself. Rules that mix the units, such as a division by a norm of all gradients or by a matrix that is computed from all units, are not of this form. For [[Adam]] the multipliers $q'_j$ have to stay fixed factors in front of the units as in (1). If they are put into the weights of the units, each unit needs its own learning rate, $\sqrt{q'_j}$ times the old one, and the small constant in the denominator changes by the same factor.
- **Experiment.** A two-layer ReLU network with $3000$ units, $5$ inputs and one output was trained by SGD with momentum and weight decay for $10$ steps with $2$ examples each. The learning rates are those of the mean-field limit, and the parts use the same ones. The training changes the predictions on other random inputs by $1.29$ in the root mean square. A part with $20=cD$ units, trained by itself as an ordinary network, has the same predictions in the run up to $10^{-14}$, but on other inputs it differs by $0.59$. Parts from statement 2, chosen with $300$ random inputs, with $78$, $225$ and $805$ units also repeat the run, and on $1000$ other inputs they differ by $0.058$, $0.026$ and $0.012$. Random parts of the same sizes with equal multipliers differ there by $0.83$, $0.54$ and $0.28$, the middle values of $9$ parts each. In a residual network with a stream of the dimension $4$, in which all layers are trained, a hidden layer with $3000$ units was replaced by a part with $160=2rT$ units. The training changes its predictions by up to $5.5$, and the part repeats them up to $10^{-14}$.

## What is known

- **Positive weights on few points.** Finitely many sums or integrals need only as many points with positive weights, by the theorems of Carathéodory and Tchakaloff ([[bayer2006proof]]). The bound $3cD/\alpha$ for random points is from [[hayakawa2023estimating]], and the coin formula is Wendel's.
- **Nearly the same function.** Without the run, $N$ units with new multipliers have an error of the order $\Sigma/\sqrt N$ by the lemma of Maurey ([[barron1993universal]], Lemma 1). [[berner2021modern]] (Proposition 6.2) use it for parts of two-layer ReLU networks. Weights on few drawn points that keep given integrals and make the error of others small are studied in [[hayakawa2022positively]].
- **The run.** In [[wang2026universal]] (Theorem 5, Appendix C) a few units with fixed multipliers, which are left out of the gradients, have nearly the same prediction after training, and the difference vanishes as the width grows. The multipliers there do not depend on the run. For two layers with the ReLU without biases, the squared loss and gradient descent on all examples, rescaled units of the wide network repeat the predictions exactly in [[guo2026how]] (Proposition B.5). The bound on their number depends on the activation patterns and not on the number of steps, so it can be the smaller one for long runs.
- **What is new here**, as far as we could find: the exact run with at most $cD$ units for any batches and any activation and for rules like Adam, layers inside a network, statement 5, and statements 2 and 3 for a run. The search covered machine learning and numerical integration, and it can have missed something.
