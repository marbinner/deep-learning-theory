---
type: result
summary: "Under a mild condition some units of a wide network, with fixed multipliers, repeat its run of Adam with the same predictions on every batch. The bound on their number depends on the number of processed examples and not on the width."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: narrow-twin-of-a-run-of-adam
architectures: ["[[Multilayer perceptron]]"]
independent-of: [target]
uses: ["[[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run]]", "[[A narrow twin of a training run can have linearly many units with the ReLU and can need quadratically many with the hyperbolic tangent]]"]
proof-uses: ["[[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run]]", "[[A narrow twin of a training run can have linearly many units with the ReLU and can need quadratically many with the hyperbolic tangent]]"]
about: ["[[Overparameterization]]", "[[Lottery ticket hypothesis]]"]
review: draft
---

[[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run|A narrow network can repeat a run of SGD on any wide one.]] The proof there uses that a step of SGD changes a matrix by a sum of few products of two lists of numbers on the units. A step of [[Adam]] does not have this form, because it divides every entry of the matrix by a number of its own. This page shows that the result is still true for Adam and [[AdamW]], under a mild condition on the run and with fixed multipliers on the units of the narrow network. It is true for every rule that multiplies each weight by a number and adds a function of the gradients of this weight. The bound on the size of the narrow network is hardly larger than for SGD. The reason is that the narrow network may start with any matrix. In each step the rule adds to the entry between two of its units the same number as to the entry between these two units in the wide network. What the units that are left out would have given is known for all passes. One new matrix at the start makes up for it in all steps at once.

**The rule.** For each step $t=1,2,\ldots$ let $G_t$ be the derivative of the loss of the step with respect to one weight. All weights of one matrix, or all biases of one layer, follow the same rule

$$\theta_{t+1}=a_t\,\theta_t+\psi_t(G_1,\ldots,G_t)\tag{1}$$

with numbers $a_t\ne0$ and functions $\psi_t$. They can be different for each layer. Such rules are called entrywise in [[yang2023tensor]] (Sections 2.1 and 2.10.1). This contains Adam and AdamW with any learning rates, where $a_t$ is one minus the decay, and also [[RMSProp]], [[AdaGrad (definition)|AdaGrad]], [[Sign descent (definition)|sign descent]], [[Lion]] and SGD with momentum. For Adam

$$\psi_t(G_1,\ldots,G_t)=-\eta_t\,\frac{\hat\mu_t}{\sqrt{\hat\nu_t}+\xi},$$

where $\hat\mu_t$ and $\hat\nu_t$ are the corrected averages of the $G$ and of their squares and $\xi\ge0$ is the small constant. If all gradients of a weight and $\xi$ are multiplied by the same positive number, $\psi_t$ stays the same. For $\xi=0$ we take $\frac00=0$. Then $\psi_t$ does not change if only the gradients are multiplied, and the same is true for sign descent and Lion. We call such rules *free of scale*. A decay that is added to the gradient before Adam divides it is not of the form (1).

**Setting.** A network has $L\ge3$ layers with any widths, $c$ outputs, biases and any activation $\varphi$. At points where it has no derivative, $\varphi'$ is any fixed number. The network is trained by rules (1) with any batches and any differentiable loss. The run contains $D$ forward passes. These are the processed examples, counted with repetition, and if wanted further inputs to which the network is applied during the run or at the end. Let $M\ge1$ be the number of those processed examples whose step comes before a later pass. We call them the $M$ passes. For the pass $s=1,\ldots,D$ and the hidden layer $l=1,\ldots,L-1$ let $h^{l,s}$ be the inputs of the units, $g^{l,s}=\varphi(h^{l,s})$ their activations, and for the $M$ passes let $u^{l,s}$ be the derivatives of the loss of the step with respect to $h^{l,s}$. We assume for $l=1,\ldots,L-2$:

- (R) let a sum of multiples of the $D$ lists $g^{l,s}$ be zero on all units of the layer. Then the part of the sum that belongs to the passes between two successive steps is zero too. These passes meet the same weights. The same is true for the $M$ lists $u^{l+1,r}$.

So (R) holds if both families of lists are linearly independent over the units of their layers. It also allows that an input is used twice in one batch. It can fail, for example if the first layer is not trained and an input is used in two steps. Then a twin as in part 1 can need more units than (2). For the lists on a layer that has at most $D$ units (R) is not needed.

**1. A narrow twin for Adam.** There is a network with $L$ layers and at most

$$(L-2)(2DM+D+M)+cD\tag{2}$$

hidden units in all layers together that has the same predictions in all $D$ passes. It is trained with the same batches and the same rule. Only if the rule is not free of scale, its gradients are divided by fixed numbers. In detail:

- each hidden unit $j$ of this network is a unit of the same layer of the wide one together with a number $q_j>0$ that is not trained. Its activation is $q_j\varphi$ in place of $\varphi$. Its weights from the input of the network, its bias and its weights to the outputs start at those of this unit and are equal to them in every pass. In every pass its input is the same as that of this unit, and in each of the $M$ passes the derivative of the loss with respect to its input is $q_j$ times that of this unit. The biases of the outputs are the same in both networks;
- only the $L-2$ matrices between two hidden layers are new at the start;
- if the rule is free of scale, it is literally the same rule with the same learning rates. For any other rule (1) the gradient of each weight is divided by a fixed number before $\psi_t$ is applied: by $q_j$ for the bias and the weights of the unit $j$ from the input and to the outputs, and by $q_kq_j$ for a weight from the hidden unit $j$ to the hidden unit $k$. The gradients of the biases of the outputs are not divided. For Adam it is the same if $\xi$ is multiplied by this number and the gradient is not changed.

No pass comes after the last step if the network is not applied to further inputs. Then $M<D$, and (2) is less than $(L-2)(2D^2+2D)+cD$. For SGD the page on SGD gives $(L-2)(2DM+D)+cD$, if one counts with $M$ in the same way. So the bound for Adam has only $(L-2)M$ units more.

**2. The ReLU.** Let $\varphi$ be the ReLU with $\varphi'(0)=0$, and let $\gamma$ be a number as in part 2 of [[A narrow twin of a training run can have linearly many units with the ReLU and can need quadratically many with the hyperbolic tangent|the page on the ReLU]], with the other conditions there. Then

$$(L-2)\Bigl(2M+\Bigl\lceil\frac{2D}\gamma\Bigr\rceil\Bigr)+c\,D\tag{3}$$

hidden units are enough. If the functions $\psi_t$ are continuously differentiable, $\gamma$ can be counted by formula (4) there under the conditions there.

**3. The square can be necessary.** Let the functions $\psi_t$ be continuously differentiable. This is so for Adam and AdamW with $\xi>0$ and a positive decay rate of the squares. Call every network with the properties in the first and the third point of part 1 a twin, whatever its number of units is. Then parts 3 and 4 of the page on the ReLU hold for the rule (1) too, with the conditions there. So for almost every start with these conditions every twin has at least $\frac D2$ units in each hidden layer but the last. If $\varphi'$ is not zero at any input of a unit in the run, it has at least $DM$ units in two successive hidden layers together. For AdamW with $\xi>0$, the hyperbolic tangent or the leaky ReLU, one of the losses named there and linearly independent inputs in the $D$ passes the starts with these conditions contain an open set that is not empty, if $M\ge2$, the layers are wide enough and the learning rates and the decay are small enough.

**4. Muon and other rules that use inner products.** Let the matrices between two hidden layers be trained by

$$W_{t+1}=a_t\,W_t+\Psi_t(G_1,\ldots,G_t)$$

with any numbers $a_t$, where the $G_t$ are now the gradients of the whole matrix, and $\Psi_t$ is defined for matrices of all shapes, is zero if all $G$ are zero, and satisfies

$$\Psi_t(JG_1J'^\top,\ldots,JG_tJ'^\top)=J\,\Psi_t(G_1,\ldots,G_t)\,J'^\top\tag{4}$$

for all matrices $J,J'$ with orthonormal columns. For square $J,J'$ this is known as bi-orthogonal equivariance ([[lau2026symmetry]], Definition 3.1). For other $J,J'$ it says in addition that rows and columns of zeros in all $G$ give the same rows and columns of zeros in $\Psi_t$ and change nothing else. This is so for [[Muon]] with a fixed number of Newton–Schulz steps. It is so with the exact polar factor too, if this is the sum of the products of the left and right singular vectors that belong to positive singular values and is not completed to a matrix with orthonormal rows or columns. If the momentum is zero, the step has to be zero. And it is so for [[Shampoo]] with a small constant $\xi>0$. Let all other weights be trained by SGD, if wanted with momentum and weight decay. Then the statement of the page on SGD holds: an ordinary narrow network whose unit $j$ has the activation $\kappa_j\,\varphi(\cdot/\kappa_j)$, which is $\varphi$ itself for the ReLU, does the same run with the same rule and at most

$$(L-2)(2DM+D+2M)+cD\tag{5}$$

hidden units. Factors in the rule that depend on the shape of the matrix are those of the wide network. The condition (R) is not needed. The other weights can also be trained by rules (1), for example by AdamW, as is usual with Muon. Then the narrow network divides the gradient of a weight of the unit $j$ by $\kappa_j$ before $\psi_t$ is applied and multiplies $\psi_t$ by $\kappa_j$.

```figure
id: size-of-the-narrow-twin-with-adam
title: With Adam too the network that repeats the run does not grow with the wide one
about: Two hidden layers with the hyperbolic tangent are trained by Adam with a decoupled decay for 6 steps with 2 examples each and are then applied to 5 further inputs. Dots: the number of units in both hidden layers of the narrow network that has the same predictions on all batches and on the further inputs, up to rounding errors of 6·10⁻¹⁵. The line at 454 is the bound (2). The other line is the number of units of the wide network.
x: width of each hidden layer | 0 .. 2000
y: hidden units | 0 .. 2000
series: wide network | 2 * x
series: bound | 454
series: narrow twin | if(abs(x - 500) < 40, 441, if(abs(x - 1000) < 40, 448, if(abs(x - 2000) < 40, 452, nan))) | dots
```

> [!notation]
> - $G_t$ — the gradient of one weight in step $t$, or in part 4 of a whole matrix.
> - $a_t$ — the factor by which the rule multiplies the old weight.
> - $\psi_t$ — the function of the gradients that the rule adds.
> - $\hat\mu_t$, $\hat\nu_t$, $\xi$ — the corrected averages and the small constant of [[Adam]]. In part 4 $\xi$ is the small constant of [[Shampoo]].
> - $c$ — the number of outputs.
> - $D$ — the number of forward passes of the run.
> - $M$ — the number of those processed examples whose step comes before a later pass.
> - $s$, $r$ — a pass, and one of these $M$ passes.
> - $h^{l,s}$, $g^{l,s}$ — the inputs of the units of layer $l$ in the pass $s$ and their activations.
> - $u^{l,s}$ — the derivatives of the loss with respect to $h^{l,s}$.
> - $q_j$ — the fixed multiplier of the unit $j$ of the narrow network.
> - $\gamma$ — a lower bound for the share of the units that are of use, as on the page on the ReLU.
> - $\Psi_t$ — the function that a rule for whole matrices adds.
> - $J$ — a matrix with orthonormal columns. $J'$ is another one.
> - $\kappa_j$ — the factor of the unit $j$ in part 4.

## Proof

We use the lemma on few units and the lemma on the new matrix of the page on SGD.

**What a twin has to satisfy.** Take a layer $l\le L-2$ and leave out the indices of layers: $g^s=g^{l,s}$ and $u^r=u^{l+1,r}$. Let $W_s$ be the matrix from layer $l$ to layer $l+1$ that the pass $s$ meets, $W_0$ its start, $z^s=W_sg^s$ and $v^r=W_r^\top u^r$. The gradient of the entry $(k,j)$ in a step is the sum of $u^{r'}_k\,g^{r'}_j$ over the passes $r'$ of its batch. So by (1) and induction over the steps

$$W_s=\alpha_s\,W_0+U^s ,\tag{6}$$

where $\alpha_s\ne0$ is the product of the $a_t$ of the steps before $s$. The entry $U^s_{kj}$ is a function of the numbers $u^{r'}_kg^{r'}_j$ with $r'$ from the steps before $s$, and this function is the same for all entries. Passes that meet the same weights have the same $\alpha_s$ and $U^s$.

Let a finite set $\mathcal{S}$ of hidden units with numbers $q_j>0$ be given, and $\mathcal{S}_l$ its part in layer $l$. For two lists on units of one layer let $\langle\zeta,\zeta'\rangle_q=\sum_jq_j\zeta_j\zeta'_j$, where the sum is over the units in $\mathcal{S}$. Put

$$F^s_k=\frac1{\alpha_s}\Bigl(z^s_k-\sum_{j\in\mathcal{S}_l}U^s_{kj}\,q_jg^s_j\Bigr),\qquad V^r_j=\frac1{\alpha_r}\Bigl(v^r_j-\sum_{k\in\mathcal{S}_{l+1}}U^r_{kj}\,q_ku^r_k\Bigr)\tag{7}$$

for $k\in\mathcal{S}_{l+1}$ and $j\in\mathcal{S}_l$. *Suppose that for each $l\le L-2$ there is a matrix $W'_0$ between these units with*

$$\sum_jW'_{0,kj}\,q_jg^s_j=F^s_k\ \text{ for all }s,\qquad\sum_kW'_{0,kj}\,q_ku^r_k=V^r_j\ \text{ for the }M\text{ passes }r\text{ and all }j\text{ with }\varphi'(h_j^{l,r})\ne0,\tag{8}$$

*and that the sums for the outputs are right:*

$$\sum_{j\in\mathcal{S}_{L-1}}q_j\,w^s_j\,g_j^{L-1,s}=\sum_jw_j^s\,g_j^{L-1,s}\ \text{ for all }s,\tag{9}$$

*where $w_j^s\in\mathbb{R}^c$ are the weights of the unit $j$ to the outputs that the pass $s$ meets. Then the network of part 1 with the units $\mathcal{S}$, the numbers $q_j$ and the starts $W'_0$ does the same run.*

For let the following be true for the weights that the pass $s$ meets: the biases and the weights from the input and to the outputs are those of the wide network, and each matrix between hidden layers has the entries $\alpha_sW'_{0,kj}+U^s_{kj}$. This is so at the start. Then the inputs of the first hidden layer are right. If those of layer $l$ are right, the units give $q_jg_j^s$, and by the first equation in (8) the inputs of layer $l+1$ without the bias are $\alpha_sF_k^s+\sum_jU^s_{kj}q_jg_j^s=z_k^s$. The predictions are right by (9), and so are the derivatives of the loss with respect to them. Now we go backward and show that the derivative of the loss with respect to the input of the unit $j$ is $q_ju_j$. In the last hidden layer the factor $q_j$ comes from the activation $q_j\varphi$. If it is true in layer $l+1$, the derivative in layer $l$ is

$$q_j\varphi'(h_j)\sum_k\bigl(\alpha_rW'_{0,kj}+U^r_{kj}\bigr)\,q_ku_k^r=q_j\varphi'(h_j)\,v_j^r=q_ju^{l,r}_j$$

by the second equation in (8). Where $\varphi'(h_j)=0$ both sides are zero. So the gradients of the bias of the unit $j$ and of its weights from the input and to the outputs are $q_j$ times those in the wide network, and that of the entry $(k,j)$ between hidden layers is $q_ku_k\,q_jg_j$. If the rule divides them by $q_j$ and by $q_kq_j$, it gets the same numbers as in the wide network. So it adds the same number to each kept weight, and the claim is true after the step. A rule that is free of scale does not need the division.

*The conditions are also necessary.* In a twin, as described in part 1, the inputs of the units and the derivatives are right. So the gradient of the entry $(k,j)$ is $q_ku_k\,q_jg_j$. By (1) its matrices have the entries $\alpha_sW'_{0,kj}+U^s_{kj}$ in all passes. Then (8) and (9) say that its inputs, derivatives and predictions are right.

**Part 1.** For the lists on $\mathcal{S}$ let $\Delta_{rs}=\langle V^r,g^s\rangle_q-\langle u^r,F^s\rangle_q$. By (7)

$$\Delta_{rs}=\frac{\langle v^r,g^s\rangle_q}{\alpha_r}-\frac{\langle u^r,z^s\rangle_q}{\alpha_s}+\sum_{k,j}q_kq_j\,u^r_k\Bigl(\frac{U^s_{kj}}{\alpha_s}-\frac{U^r_{kj}}{\alpha_r}\Bigr)g_j^s .\tag{10}$$

By the lemma on the new matrix, for inner products with the weights $q_j$, there is a matrix $W'_0$ with (8), if

- (i) every linear relation between the lists $g^s$ on $\mathcal{S}_l$ holds between the $F^s$, and every one between the $u^r$ on $\mathcal{S}_{l+1}$ holds between the $V^r$;
- (ii) $\Delta_{rs}=0$ for all $M$ passes $r$ and all $D$ passes $s$.

*The equations (ii).* If all units of both layers are taken with $q_j=1$, (6) gives $F^s=W_0g^s$ and $V^r=W_0^\top u^r$, so $\Delta_{rs}=0$. If the numbers $q_k$ of one of the two layers are fixed, $\Delta_{rs}$ is linear plus a constant in those of the other. So go from the last hidden layer to the first. For the last one take the $cD$ equations (9) and the $DM$ equations $\Delta_{rs}=0$ for $l=L-2$, in which all units of layer $L-2$ have $q_j=1$. For a layer $l'$ between the first and the last one take the equations $\Delta_{rs}=0$ for $l=l'$, with the numbers that are already chosen in layer $l'+1$, and those for $l=l'-1$ in which all units of layer $l'-1$ have $q_j=1$. For the first layer take only the former. Each time these are linear equations for the numbers $q_j$ of one layer, and $q_j=1$ for all its units is a solution. For the equations with the layer above this is so by the choice in the step before. By the lemma on few units they have a solution $q_j\ge0$ that is positive on a given finite set $\mathcal{R}$ of units and on at most as many others as there are equations. There are $cD+2(L-2)DM$ equations in all. Let $\mathcal{S}$ be the set of the units with $q_j>0$. Then (9) and (ii) hold.

*The relations (i).* For each $l\le L-2$ let $\mathcal{R}$ contain at most $D$ units of layer $l$ on which the lists $g^s$ have the same rank as on the whole layer, and at most $M$ units of layer $l+1$ on which this is so for the $u^r$. If a rank is zero, take one unit. Let $\sum_s\rho_s g^s=0$ on $\mathcal{S}_l$. Then this is true on all units of layer $l$, because the ranks agree. By (R) it is true for each group of passes that meet the same weights. In one group $\alpha_s=\alpha$ and $U^s=U$ and $W_s=W$ are the same, so the sum of the $\rho_s F_k^s$ over the group is

$$\frac1\alpha\Bigl(\Bigl(W\sum_s\rho_s g^s\Bigr)_k-\sum_{j\in\mathcal{S}_l}U_{kj}\,q_j\sum_s\rho_s g_j^s\Bigr)=0 .$$

In the same way relations between the $u^r$ hold between the $V^r$. If a layer has at most $D$ units, keep all of them with $q_j=1$ instead. This solves its equations. By (6) and (7) $F^s=W_0g^s$ or $V^r=W_0^\top u^r$ for the lists on this layer, so its relations hold without (R). So (i) holds. The number of units is at most $(L-2)(D+M)+cD+2(L-2)DM$, which is (2).

**Part 2.** Let $\mathcal{R}$ be the set that part 2 of the page on the ReLU constructs. It has at most $(L-2)(M+\lceil2D/\gamma\rceil)$ units, and its construction uses only the lists $g^{l,s}$ and $u^{l,r}$ of the run and not the rule. It has two properties for each $l\le L-2$. (a) If $r$ is one of the $M$ passes and numbers $\rho_s$ satisfy $\sum_s\rho_s g_j^s=0$ for all units $j$ of layer $l$ in $\mathcal{R}$ whose input in $r$ is not positive, then $\rho_s=0$ for all $s\ne r$. (b) The $D$ lists $g^s$ are linearly independent on the units of $\mathcal{R}$ in layer $l$, and so are the $M$ lists $u^r$ on those in layer $l+1$.

For $s=r$ the last sum in (10) is zero. So the equations (9) and $\Delta_{rr}=0$ for all $l$ and $r$ are linear in all numbers $q_j$ together, and $q_j=1$ is a solution. By the lemma on few units there is a solution $q_j\ge0$ that is positive on $\mathcal{R}$ and on at most $cD+(L-2)M$ other units. This gives the count (3). For each $r$ we now look for numbers $\zeta_j$ at the units $j$ of $\mathcal{S}_l$ whose input in $r$ is not positive, with

$$\sum_j\zeta_j\,q_jg_j^s=-\Delta_{rs}\quad\text{for }s=1,\ldots,D.$$

They exist if every linear relation between the left sides holds between the right sides. Let $\sum_s\rho_s q_jg_j^s=0$ for all these $j$. By (a) $\rho_s=0$ for $s\ne r$, and $\Delta_{rr}=0$. So this is true. Add $\zeta_j$ to $V_j^r$ at these units. Then (ii) holds, and (i) holds because by (b) there are no linear relations. The lemma on the new matrix gives $W'_0$ with the new $V^r$. The change was made only where $\varphi'$ is zero, so (8) holds.

**Part 3 and the rest of part 2.** We go through the proofs on the page on the ReLU and name the places where they use the rule.

*Copies.* If several units of a twin belong to the same unit of the wide network, replace them by one whose $q$ is the sum of theirs, and take the averages of their rows and columns in $W'_0$ with the weights $q$. The equations (8) and (9) stay true, because $U^s$ depends only on the units of the wide network.

*The lemma on free inputs.* Its first claim holds because the $\psi_t$ are continuously differentiable. In its second part the start $W_0(\tau)$ of the matrix to a layer has to satisfy $W_s(\tau)\,g^{l-1,s}=h^{l,s}(\tau)-b^{l,s}(\tau)$. Formula (6) holds for the first matrix too, with the inputs of the passes in place of the $g^s$. So for $l=1$ let $g^{0,s}$ be these inputs. By (6) this says

$$W_0(\tau)\,g^{l-1,s}=\frac1{\alpha_s}\bigl(h^{l,s}(\tau)-b^{l,s}(\tau)-U^s(\tau)\,g^{l-1,s}\bigr).$$

Here the biases $b^{l,s}(\tau)$ and the $U^s(\tau)$ follow by the rule from the lists $u^{l,r}(\tau)$, which are already known, and from the lists $g^{l-1,r}$, which do not depend on $\tau$. The right side is continuously differentiable in $\tau$. All else is the same. So the lemma holds, and so does the way to count $\gamma$, which uses the rule only through this lemma.

*Part 3 there.* Formula (10) there becomes

$$F_k^s=\chi_k^s-\frac1{\alpha_s}\sum_jU^s_{kj}\,(q_j-1)\,g_j^s,\qquad\chi^s_k=(W_0g^s)_k ,$$

where the sum is over all units of layer $l$ and $q_j=0$ outside of $\mathcal{S}_l$. The $U^s_{kj}$ depend on $u^{r'}$ of earlier steps only. So for fixed $q_j$ the map from the $\chi_k^s$ to the $F_k^s$ has again a triangular derivative with ones on the diagonal. The rest is the same with $q_j$ in place of $\kappa_j^2$ and with $F_k^s$ in place of $F_k^s/\kappa_k$.

*Part 4 there.* Write $W_0=W_0YY^++E$ as there, with the matrix $Y$ of the columns $g^s$, its pseudoinverse $Y^+$ and $EY=0$. For fixed inputs of layer $l$ the inputs of layer $l+1$ are $W_sg^s=\alpha_sW_0g^s+U^sg^s$ plus the bias. So neither they nor anything behind them nor the $U^s$ depend on $E$. Since $v^r=\alpha_rW_0^\top u^r+U^{r\top}u^r$, the matrix $E$ appears in (10) only in $\sum_{j\in\mathcal{S}_l}q_j\,(E^\top u^r)_j\,g_j^s$, as in (11) there. As $\varphi'$ is not zero, (8) holds for all units $j$, so a twin satisfies $\Delta_{rs}=0$ for all $r$ and $s$. The rest is the same.

*Such starts exist.* The argument there starts with learning rates and decay zero, where no weight changes. The three properties stay true under small changes of all weights that the passes meet. For Adam with $\xi>0$ the changes tend to zero with the learning rates and the decay, for all starts near the given one.

*Adam with $\xi>0$ is continuously differentiable.* The average $\hat\mu_t$ is a linear function of the vector $(G_1,\ldots,G_t)$, and $\sqrt{\hat\nu_t}$ is a norm $\lVert\cdot\rVert_\star$ of it that comes from an inner product, because the decay rate of the squares is positive. Away from zero $\hat\mu_t/(\sqrt{\hat\nu_t}+\xi)$ is continuously differentiable. At zero it has the derivative $\hat\mu_t/\xi$. Near zero the derivative is $\hat\mu_t/(\lVert\cdot\rVert_\star+\xi)$ minus $\hat\mu_t$ times the derivative of the norm, which is bounded, divided by $(\lVert\cdot\rVert_\star+\xi)^2$. The second part tends to zero with the argument, so the derivative is continuous. As a function of $\hat\nu_t$ alone the expression has no derivative at zero, as [[yang2023tensor]] note in Section 2.1. As a function of the gradients it has one.

**Part 4.** Let $u^r$ and $g^r$ be as in part 1, for the passes $r$ of the first $t$ steps, and let them be the columns of the matrices $Q$ and $Y$. Let $Q^\top Q=\Gamma\Lambda\Gamma^\top$ with a diagonal matrix $\Lambda$ of the positive eigenvalues and orthonormal columns of $\Gamma$, and $Y^\top Y=\Gamma'\Lambda'\Gamma'^\top$ in the same way. We take a fixed choice of $\Gamma$ for each matrix $Q^\top Q$. Then $J=Q\Gamma\Lambda^{-1/2}$ and $J'=Y\Gamma'\Lambda'^{-1/2}$ have orthonormal columns with the same spans as those of $Q$ and $Y$. So $G_i=J\hat G_iJ'^\top$ for the gradients of all these steps, with $\hat G_i=J^\top G_iJ'$. If $Q$ or $Y$ is zero, all gradients are zero. Otherwise (4) gives

$$\Psi_t(G_1,\ldots,G_t)=J\,\Psi_t(\hat G_1,\ldots,\hat G_t)\,J'^\top=\sum_{r,r'}C_{rr'}\,u^r\bigl(g^{r'}\bigr)^\top$$

with $C=\Gamma\Lambda^{-1/2}\,\Psi_t(\hat G_1,\ldots,\hat G_t)\,\Lambda'^{-1/2}\Gamma'^\top$. As $\hat G_i$ is a sum of products $J^\top u^r(J'^\top g^r)^\top$ over the passes of step $i$, and $J^\top Q=\Lambda^{-1/2}\Gamma^\top Q^\top Q$ and $J'^\top Y$ is of the same form, the matrix $C$ is a function of the inner products $\langle u^r,u^{r'}\rangle$ and $\langle g^r,g^{r'}\rangle$. For one step of Shampoo this is the computation in Appendix B.10 of [[qiu2025hyperparameter]], who say that it can be done for Muon in the same way. So $W_sg^s$ is a multiple of $W_0g^s$ plus a sum of the $u^r$ with factors that depend on inner products, and in the same way for the transpose. Hence the run is a program in the sense of the page on SGD. For each matrix its products with $W_0$ give $DM+D+M$ in (1) there. The inner products $\langle g^r,g^s\rangle$ with $r$ among the $M$ passes and any $s$ are $\frac12M(M+1)+M(D-M)$ sums, and the $\langle u^r,u^{r'}\rangle$ are $\frac12M(M+1)$ sums. Together with the $cD$ sums for the outputs this is (5).

Parts 1 and 2 there give a narrow network as an ordinary one with the lists $\kappa_ju_j$ and $\kappa_jg_j$, where $\kappa_j^2$ are the weights in the inner products. These lists have the same inner products as those of the wide network. So $C$ is the same, and the rule $\Psi_t$ adds $\kappa_k\bigl(\sum C_{rr'}u_k^rg_j^{r'}\bigr)\kappa_j$ to the entry $(k,j)$, as it has to be.

If the other weights follow rules (1), their steps happen inside the units. A weight of the unit $j$ of the narrow network is $\kappa_j$ times that of the wide one, and so is its gradient. So the rule, changed as in part 4, adds $\kappa_j$ times the right number.

*The examples.* For Muon let $X$ be the momentum, a sum of the $G_i$ with fixed factors. In (4) it becomes $JXJ'^\top$, and its Frobenius norm does not change. A Newton–Schulz step is a sum of multiples of $X(X^\top X)^i$ with $i=0,1,2,\ldots$, and for $JXJ'^\top$ in place of $X$ this is $J\,X(X^\top X)^iJ'^\top$. So every such step satisfies (4). The polar factor does so too, because $JXJ'^\top$ has the positive singular values of $X$, and its singular vectors for them are $J$ and $J'$ times those of $X$. For Shampoo the matrix on the left is $\xi I$ plus the sum of the $G_iG_i^\top$. It becomes $\xi I+J(\sum_iG_iG_i^\top)J^\top$, and each power of this times $J$ is $J$ times the same power of $\xi I+\sum_iG_iG_i^\top$. The same is true on the right. $\square$

> [!notation]
> - $z^s$, $v^r$ — the products $W_sg^s$ and $W_r^\top u^r$.
> - $\alpha_s$, $U^s$ — the factor of the start in $W_s$, and the rest of $W_s$.
> - $\mathcal{S}$ — the units of the narrow network. $\mathcal{S}_l$ are those in layer $l$.
> - $\mathcal{R}$ — units that are kept in any case.
> - $F^s$, $V^r$ — what the new matrix and its transpose have to give.
> - $\Delta_{rs}$ — the difference of two inner products that have to be equal.
> - $\zeta$ — a list of numbers on units.
> - $\rho_s$ — the coefficients of a linear relation between passes.
> - $\tau$ — the parameter of a curve of starts, as on the page on the ReLU.
> - $\chi_k^s$ — the entries of $W_0g^s$. On the page on the ReLU they are written $\xi_k^s$.
> - $E$ — the part of $W_0$ that is zero on all $g^s$.
> - $Q$, $Y$ — the matrices with the columns $u^r$ and $g^r$. In part 3 $Y$ has the columns $g^s$ for all $D$ passes.
> - $\Gamma$, $\Lambda$ — the eigenvectors and the positive eigenvalues of $Q^\top Q$. $\Gamma'$ and $\Lambda'$ are those of $Y^\top Y$.
> - $C$ — the matrix of the factors $C_{rr'}$.

## Remarks

- **What is different from SGD.** With SGD the change of the matrix is a sum of few products of lists, and the twin keeps the inner products in it. With Adam the change $U^s$ has in general a high rank, and we know no short list of sums over units that describes its products with the $g^s$. The twin does not need them. It has the exact entries of $U^s$ for its own units.
- **What it means.** As on the page on SGD the twin is chosen with knowledge of the whole run, and on inputs that are not among the $D$ passes the two networks can differ. So this is not a way to train a small network: the wide one has to be trained first. The twin is also not a network of the original kind. Its units have multipliers, and for $\xi>0$ its gradients are divided by them. The bound grows with the square of the run. For $D=M=10^4$ it is about $2\cdot10^8$ units for each matrix between hidden layers, far more than the widths in use. What the theorem says is this: if (R) holds, the predictions in the $D$ passes of a run of Adam do not show that more units than (2) are needed, if units with multipliers are allowed.
- **The multipliers.** A unit with the activation $q_j\varphi$ is not a unit of the original network. If $q_j$ is a whole number, it does the same as $q_j$ copies of the unit in an ordinary network, and for these the rule is not changed. For the ReLU one can move $q_j$ into the weights of the unit. Then the learning rates of these weights and $\xi$ have to be changed too.
- **What is not covered.** A matrix that leads from the units of a layer to the same units, as in a recurrent network, gives equations that contain products of two unknown numbers $q_j$ of the same layer, and the lemma on few units does not apply. A division by the norm of all gradients is covered only if the factors of the wide run are used in the narrow one. A penalty on the weights whose gradient passes through Adam is not of the form (1), because then the change of a weight depends on its start.
- **Infinite width.** With several hidden layers the predictions of runs with Adam converge for growing width in the maximal update parametrization, for smooth activations and random starts without biases ([[yang2023tensor]], Theorem 2.7.3). By part 1 the limits are limits of predictions of networks with at most (2) units, if (R) holds. We do not know whether one finite network has exactly these predictions, because the $q_j$ and $W'_0$ need not stay bounded.
- **Experiment.** Networks with two hidden layers of $500$, $1000$ and $2000$ units each and the hyperbolic tangent were trained by Adam on all weights for $6$ steps with $2$ examples each, and then applied to $5$ further inputs. The training changes a prediction by up to $0.3$. The twins have $441$, $448$ and $452$ units in all, and the bound (2) is $454$. They got nothing from the wide run but their start and their multipliers, by which their gradients are divided. All predictions agree up to $6\cdot10^{-15}$. At the end the biases and the weights from the input and to the output are those of the same units of the wide network up to $10^{-12}$. With the ReLU, $70$ random units kept in each layer and the short list of equations of part 2, a twin of a network with two layers of $1000$ units has $201$ units in all. The number $70$ was chosen by us and does not come from (3). A network with two ReLU layers of $1000$ units whose inner matrix is trained by Muon has a twin with $452$ units. In these runs too the predictions agree up to $10^{-14}$. For a scale, random networks of the size of the twins differ from the wide ones by $0.06$ to $0.4$.

## What is known

- **Runs with Adam.** [[wang2026universal]] keep few units with fixed weights and divide their gradients by these weights, for Adam too (Section 5, Appendix C). The prediction after the training is then nearly the same, if it has a certain analytic form in the start. For deep networks the size is left open. The converse direction is exact: if all units are copied equally often and the rule is rescaled, the predictions stay equal in the whole run ([[ma2026mupscaling]], Theorem C.5).
- **Infinite width.** [[yang2023tensor]] prove for rules that treat every weight by itself that from random starts the predictions converge for growing width (Theorem 2.7.3). Equality at a finite width is not treated.
- **Muon and Shampoo.** That a step is a sum of products of the lists $u^r$ and $g^{r'}$ with factors from inner products is known for one step of Shampoo ([[qiu2025hyperparameter]], Appendix B.10). Part 4 combines this for all steps with the page on SGD.
- **What is new here**, as far as we could find: the exact narrow twins for Adam with several hidden layers and for Muon, and the lower bounds. The search can have missed something.
