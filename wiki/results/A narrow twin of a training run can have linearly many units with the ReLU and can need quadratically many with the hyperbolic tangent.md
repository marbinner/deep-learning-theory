---
type: result
summary: "If enough units of a wide ReLU network are silent on each example, units in proportion to the length of its training run can repeat it. For the hyperbolic tangent and three or more layers their number can have to grow with its square."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-23"
experiment: linear-twin-of-a-relu-network
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Stochastic gradient descent (definition)]]"]
independent-of: [target]
uses: ["[[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run]]"]
proof-uses: ["[[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run]]"]
about: ["[[Overparameterization]]", "[[Lottery ticket hypothesis]]"]
review: draft
---

[[With SGD a training run at any width is repeated exactly by a network whose size depends only on the run|A narrow network can repeat the training run of any wide one.]] It consists of units of the wide network, with new matrices between the hidden layers. The bound on its size there grows with the square of the number of processed examples if there are three or more layers. This page shows for which activations the square can be needed. It is needed for the hyperbolic tangent, the leaky ReLU and every other activation that is not affine and that is smooth with a derivative different from zero, except at isolated points. For each of them there are runs that use each example once and an open set of starts for which every narrow network of this kind has a number of units of the order of the square. For the ReLU the square is not needed if enough units are silent on each example, that is, if they have a negative input there. For any two passes a fixed share of the units has to have a negative input in the one and a positive input in the other. Then the number of units can grow in proportion to the number of examples. This share is small if two examples are much alike. The reason is that the derivative at a ReLU unit with a negative input is zero in any case. So the new matrix may give any value to this unit in the backward pass.

**Setting.** A network has $L\ge3$ layers with any widths, $c$ outputs, biases and a continuous activation $\varphi$. It is trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with any batches, any differentiable loss, any learning rates for each layer and step, and if wanted with weight decay and with momentum whose buffers start at zero. Without gradients the decay, together with the momentum, would not make a weight zero at any step of the run. This means that the numbers $\alpha_s$ in formula (5) below are not zero. Without momentum it is enough that no single step does it. At points where $\varphi$ has no derivative, $\varphi'$ is any fixed number. For the ReLU it is zero.

The run contains $D$ forward passes. These are the processed examples, counted with repetition, and if wanted further inputs to which the network is applied during the run or at the end. On the page on narrow networks this number is written $D+P$. Let $M\ge1$ be the number of those passes whose derivatives change weights that a later pass meets. For the pass $s=1,\ldots,D$ and the hidden layer $l=1,\ldots,L-1$ let $h^{l,s}$ be the inputs of the units, $g^{l,s}=\varphi(h^{l,s})$ their activations, and for the $M$ passes let $u^{l,s}$ be the derivatives of the loss of the step with respect to $h^{l,s}$.

A *twin* is a network with $L$ layers and at least one unit in each hidden layer that is trained by the same rule with the same batches and learning rates and consists of units of the wide network. This means: each of its hidden units $j$ belongs to a unit of the same layer of the wide network and has a number $\kappa_j>0$. Its activation is $\kappa_j\,\varphi(\cdot/\kappa_j)$, which is $\varphi$ itself for the ReLU and the leaky ReLU. In every pass its input is $\kappa_j$ times that of the unit in the wide network, and so are its derivative in the $M$ passes, its bias, its weights from the input of the network and its weights to the outputs. The predictions and the biases of the outputs are the same as in the wide network. Only the matrices between two hidden layers are new. The twin that the page on narrow networks constructs is of this kind.

**1. A twin from free entries.** Call a unit *silent* in a pass if $\varphi$ and $\varphi'$ are zero at its input. For the ReLU these are the units whose input is not positive. The new matrix has to give the right forward product in each pass and the right backward product in each of the $M$ passes. At a unit that is silent in the pass $r$ the value of the backward product does not matter, because it is multiplied by $\varphi'=0$. We call this value a *free entry* of the pass $r$.

Choose for each of the $M$ passes $r$ a set $\mathcal{P}_r$ of passes that contains $r$. For each pass $s$ outside of $\mathcal{P}_r$ the free entries of $r$ have to make up for an equation between the passes $r$ and $s$, and (a) says that they can. For $s$ in $\mathcal{P}_r$ the factors $\kappa_j$ are chosen such that the equation holds. Let $\mathcal{R}$ be a finite set of hidden units with two properties for each $l=1,\ldots,L-2$:

- (a) for each of the $M$ passes $r$: if numbers $a_1,\ldots,a_D$ satisfy $\sum_sa_s\,g^{l,s}_j=0$ for all units $j$ of layer $l$ in $\mathcal{R}$ that are silent in $r$, then $a_s=0$ for all $s$ outside of $\mathcal{P}_r$;
- (b) the $D$ lists $(g^{l,s}_j)_j$ over the units $j$ of layer $l$ in $\mathcal{R}$ are linearly independent, and so are the $M$ lists $(u^{l+1,r}_k)_k$ over the units $k$ of layer $l+1$ in $\mathcal{R}$.

Then there is a twin with at most

$$\lvert\mathcal{R}\rvert+c\,D+2(L-2)\sum_r\lvert\mathcal{P}_r\rvert\tag{1}$$

hidden units in all layers together. If $\mathcal{P}_r=\{r\}$ for all $r$, it has at most

$$\lvert\mathcal{R}\rvert+c\,D+(L-2)\,M\tag{2}$$

units. With all $D$ passes in each $\mathcal{P}_r$ condition (a) is empty. If the lists in (b) are linearly independent over all units of their layers, there is a set $\mathcal{R}$ with at most $(L-2)(D+M)$ units that satisfies (b). So (1) is then a bound for every activation, and it grows with $D\,M$. Without this condition the page on narrow networks gives a bound of the same order.

**2. The ReLU: linearly many units can be enough.** Let $\varphi$ be the ReLU, $M\ge2$ and $D\ge9$. Let the $M$ lists $u^{l+1,r}$ be linearly independent over all units of their layer, for $l=1,\ldots,L-2$. Let $\gamma>0$ be a number such that for each $l\le L-2$, each of the $M$ passes $r$ and all numbers $a_s$, $s\ne r$, that are not all zero, at least the share $\gamma$ of the units $j$ of layer $l$ is silent in $r$ and has $\sum_{s\ne r}a_s\,g^{l,s}_j\ne0$. Then a set $\mathcal{R}$ as in 1 with $\mathcal{P}_r=\{r\}$ exists, and there is a twin with at most

$$(L-2)\Bigl(2M+\Bigl\lceil\frac{2D}\gamma\Bigr\rceil\Bigr)+c\,D\tag{3}$$

hidden units. This is linear in $D$ as long as $\gamma$ does not fall when $D$ grows. The number $\gamma$ can be counted if the inputs of the $D$ passes are linearly independent and the derivative of the loss is continuously differentiable. For almost every start for which no unit has the input zero in the run, every $\gamma>0$ is allowed that is at most

$$\min_{l,\;r,\;s\ne r}\bigl(\text{share of the units of layer }l\text{ that are silent in }r\text{ and not in }s\bigr)\;-\;\frac D{m_l}.\tag{4}$$

Here $m_l$ is the width of layer $l\le L-2$, $r$ goes over the $M$ passes and $s$ over all.

In 3 and 4 let the inputs of the $D$ passes be linearly independent, so that no example is used twice, and let the derivative of the loss be continuously differentiable.

**3. Linearly many units are necessary.** For almost every start for which

- $\varphi$ is twice continuously differentiable near every input of a hidden unit in the run, and
- the lists $g^{l,s}$, $s=1,\ldots,D$, are linearly independent for each $l\le L-2$,

the following holds for every twin and every $l\le L-2$. If the units of the twin in layer $l+1$ belong to $N$ different units of the wide network, it has at least $\frac N{N+1}D$ units in layer $l$. So it has at least $\frac D2$ units in each hidden layer but the last. The last one has to give $c$ sums in each pass. For networks with one hidden layer [[A few units of a wide layer repeat its training run exactly if they get new multipliers|$cD$ units are needed in general]].

**4. Without silent units the square is necessary.** Let $M\ge2$ and take a layer $l\le L-2$. For almost every start for which

- near every input of a hidden unit in the run $\varphi$ is twice continuously differentiable, and its derivative is not zero there,
- the lists $g^{i,s}$, $s=1,\ldots,D$, are linearly independent for each $i<l$, and for $i=l$ they stay so if any $DM$ units are left out,
- the $M$ lists $u^{l+1,r}$ are linearly independent,

every twin has at least $D\,M$ units in the layers $l$ and $l+1$ together. This also covers a ReLU network in which every hidden unit has a positive input in every pass. So the silent units in part 2 cannot be left out.

*Such starts exist.* Let $\varphi$ not be affine, and let it be twice continuously differentiable with a derivative that is not zero, except at isolated points. This is so for the leaky ReLU, for the hyperbolic tangent and for every real-analytic function that is not affine. Let the loss be the squared loss, the cross-entropy loss with two or more classes, or the logistic loss with one output. If the layers are wide enough and the learning rates and the decay small enough, the starts with these three properties contain an open set that is not empty.

```figure
id: units-of-the-twin-by-activation
title: Twins of ReLU networks with a fixed number of units for each pass, and the bounds without silent units
about: Two hidden layers. Dots: units in both hidden layers of twins of ReLU networks with 2000 units in each layer that learn 12, 24, 48 or 96 examples, each once, and are then applied to 5 further inputs. The twins were given 5 random units in each layer for each pass. All predictions agree up to 2·10⁻¹⁴. Upper curve: the bound (1) for every activation, with all passes in each set. Lower curve: by part 4 no twin has fewer units if its conditions hold, for example with the hyperbolic tangent or the leaky ReLU. The upper end of the axis is the number of units of the wide network.
x: processed examples | 0 .. 120
y: units of the twin in all | 0 .. 4000
series: bound for every activation | 2*x*(x+5) + 2*(x+5) + x
series: necessary without silent units | x*(x+5)
series: ReLU twins | if(abs(x - 12) < 1, 170, if(abs(x - 24) < 1, 290, if(abs(x - 48) < 1, 530, if(abs(x - 96) < 1, 1010, nan)))) | dots
```

> [!notation]
> - $c$ — the number of outputs.
> - $D$ — the number of forward passes of the run: processed examples and further applications.
> - $M$ — the number of those passes whose derivatives change weights that a later pass meets.
> - $s$, $r$ — a pass, and one of these $M$ passes.
> - $h^{l,s}$ — the inputs of the units of layer $l$ in the pass $s$.
> - $g^{l,s}$ — their activations.
> - $u^{l,s}$ — the derivatives of the loss with respect to $h^{l,s}$.
> - $\kappa_j$ — the factor of the unit $j$ of the twin. In the proof $\langle\cdot,\cdot\rangle_\kappa$ is the inner product over the units of the twin with the factors $\kappa_j^2$.
> - $\mathcal{P}_r$ — the passes $s$ for which the equation between $r$ and $s$ is satisfied by the factors $\kappa_j$ and not by the free entries.
> - $\mathcal{R}$ — a set of units that the twin keeps in any case.
> - $a_s$ — any numbers, one for each pass.
> - $\gamma$ — a lower bound for the share of the units that are of use for (a).
> - $N$ — the number of different units of the wide network to which the units of the twin in layer $l+1$ belong.

## Proof

We use the two lemmas and formula (5) of the page on narrow networks. They are called the lemma on few units and the lemma on the new matrix there.

**What a twin is.** Take a layer $l\le L-2$ and leave out the indices of layers: $g^s=g^{l,s}$ and $u^r=u^{l+1,r}$. Let $W_s$ be the matrix from layer $l$ to layer $l+1$ that the pass $s$ meets, $z^s=W_sg^s$ the input of layer $l+1$ without the bias, and $v^r=W_r^\top u^r$. Then $u^{l,r}_j=\varphi'(h^{l,r}_j)\,v^r_j$. As in formula (5) there

$$W_s=\alpha_s\,W_0-\sum_{r'}\beta_{r's}\,u^{r'}(g^{r'})^\top\tag{5}$$

with the matrix $W_0$ of the start. The sum is over the $M$ passes, $\beta_{r's}=0$ if the step of $r'$ is not before that of $s$, and the numbers $\alpha_s$ and $\beta_{r's}$ depend only on the rule, the layer and the steps. By the assumption in the setting $\alpha_s\ne0$.

Let a finite set $\mathcal{S}$ of hidden units with numbers $\kappa_j>0$ be given, and $\mathcal{S}_l$ its part in layer $l$. For two lists on units of one layer let $\langle\psi,\psi'\rangle_\kappa=\sum_j\kappa_j^2\psi_j\psi'_j$, where the sum is over the units in $\mathcal{S}$. Without the index the sum is over all units of the layer and has no factors. We write $\kappa\psi$ for the list with the entries $\kappa_j\psi_j$ on the units in $\mathcal{S}$. Put

$$F^s_k=\frac{\kappa_k}{\alpha_s}\Bigl(z^s_k+\sum_{r'}\beta_{r's}\langle g^{r'},g^s\rangle_\kappa\,u^{r'}_k\Bigr),\qquad V^r_j=\frac{\kappa_j}{\alpha_r}\Bigl(v^r_j+\sum_{r'}\beta_{r'r}\langle u^{r'},u^r\rangle_\kappa\,g^{r'}_j\Bigr)\tag{6}$$

for $k$ in $\mathcal{S}_{l+1}$ and $j$ in $\mathcal{S}_l$. *The set and its numbers belong to a twin if and only if two things hold. For each $l\le L-2$ there is a matrix $W'_0$ with*

$$W'_0\,(\kappa g^s)=F^s\ \text{ for all }s,\qquad\bigl(W_0'^\top(\kappa u^r)\bigr)_j=V^r_j\ \text{ for the }M\text{ passes }r\text{ and all }j\text{ with }\varphi'(h^{l,r}_j)\ne0,\tag{7}$$

*and the sums for the outputs over the units $j$ of the last hidden layer are right:*

$$\sum_{j\in\mathcal{S}_{L-1}}\kappa_j^2\,w^s_j\,g^{L-1,s}_j=\sum_jw_j^s\,g_j^{L-1,s}\ \text{ for all }s,\tag{8}$$

*where $w^s_j\in\mathbb{R}^c$ are the weights of the unit $j$ to the outputs that the pass $s$ meets.* For let the claims of the definition hold in all passes before $s$. Then the matrix of the twin in the pass $s$ is $\alpha_sW'_0-\sum_{r'}\beta_{r's}\,(\kappa u^{r'})(\kappa g^{r'})^\top$. By the first equation in (7) it maps $\kappa g^s$ to $\kappa z^s$, and this is what the inputs of layer $l+1$ have to be. By the second its transpose maps $\kappa u^r$ to a list with the entries $\kappa_jv^r_j$ at the units with $\varphi'(h^{l,r}_j)\neq0$. At the other units the derivative $u_j^{l,r}$ is zero in both networks. By (8) the predictions are right, and so are the derivatives of the loss with respect to them. The gradients of the weights of the unit $j$ from the input and to the outputs and of its bias are then $\kappa_j$ times those in the wide network. So the claims hold for the pass $s$ too, and (7) and (8) are sufficient. In the same way they are necessary.

Several units of a twin can belong to the same unit of the wide network. If they are replaced by one with the sum of their $\kappa_j^2$ as its square, there is a twin again: sum the rows and columns of $W'_0$ over these units, each times its $\kappa$ and divided by the $\kappa$ of the new unit. This does not raise the number of units in any layer. So for lower bounds we can take $\mathcal{S}$ as a set, where $N$ counts different units.

For a pass $s$ and one of the $M$ passes $r$ let $\Delta_{rs}=\langle V^r,\kappa g^s\rangle-\langle\kappa u^r,F^s\rangle$ with the plain inner product of lists on $\mathcal{S}_l$ and on $\mathcal{S}_{l+1}$. By (6)

$$\Delta_{rs}=\frac{\langle v^r,g^s\rangle_\kappa}{\alpha_r}-\frac{\langle u^r,z^s\rangle_\kappa}{\alpha_s}+\sum_{r'}\Bigl(\frac{\beta_{r'r}}{\alpha_r}-\frac{\beta_{r's}}{\alpha_s}\Bigr)\langle u^{r'},u^r\rangle_\kappa\,\langle g^{r'},g^s\rangle_\kappa .\tag{9}$$

If all units are taken with $\kappa_j=1$, (5) gives $F^s=W_0g^s$ and $V^r=W_0^\top u^r$, and then $\Delta_{rs}=0$. As a function of the numbers $\kappa_j^2$ of one of the two layers, $\Delta_{rs}$ is linear plus a constant. For $s=r$ the last sum in (9) is zero.

**Part 1.** *The factors.* First let $\mathcal{P}_r=\{r\}$ for all $r$. Take the $cD$ equations (8) and the equations $\Delta_{rr}=0$ for all $l\le L-2$ and all $r$. They are linear in the numbers $\kappa_j^2$ of all hidden units, and $\kappa_j^2=1$ for all units is a solution. By the lemma on few units they have a solution with numbers $\kappa_j^2\ge0$ that are positive on $\mathcal{R}$ and on at most $cD+(L-2)M$ other units.

In general go from the last hidden layer to the first. For the last one take (8) and the equations $\Delta_{rs}=0$, $s\in\mathcal{P}_r$, for $l=L-2$, in which all units of layer $L-2$ have $\kappa_j=1$. For a layer $l'$ between the first and the last one take the equations $\Delta_{rs}=0$, $s\in\mathcal{P}_r$, for $l=l'$ with the numbers that are already chosen in layer $l'+1$, and those for $l=l'-1$ in which all units of layer $l'-1$ have $\kappa_j=1$. For the first layer take only the former. Each time these are linear equations for the numbers $\kappa_j^2$ of one layer. They are solved by $\kappa_j^2=1$, for the equations with the layer above by the choice in the step before. So the lemma on few units applies in each layer. There are $cD+2(L-2)\sum_r\lvert\mathcal{P}_r\rvert$ equations in all.

In both cases let $\mathcal{S}$ be the set of the units with $\kappa_j>0$. Then (8) holds, and $\Delta_{rs}=0$ for all $l\le L-2$, all $r$ and all $s\in\mathcal{P}_r$.

*The matrices.* For each $r$ we change $V^r$ at the units that are silent in $r$. We look for numbers $\psi_j$ with

$$\sum_j\psi_j\,\kappa_j\,g^s_j=-\Delta_{rs}\quad\text{for }s=1,\ldots,D,$$

where the sum is over the units of $\mathcal{S}_l$ that are silent in $r$. Such numbers exist if every linear relation between the left sides holds between the right sides. Let $\sum_sa_s\,\kappa_jg_j^s=0$ for all these units. By (a) $a_s=0$ outside of $\mathcal{P}_r$, and for $s$ in $\mathcal{P}_r$ the right side is zero. So $\sum_sa_s\Delta_{rs}=0$. Add $\psi_j$ to $V_j^r$ at these units. With the new lists $\langle V^r,\kappa g^s\rangle=\langle\kappa u^r,F^s\rangle$ for all $r$ and $s$. This is condition (ii) of the lemma on the new matrix. Its condition (i) holds because by (b) there are no linear relations between the lists $\kappa g^s$ or between the lists $\kappa u^r$. So there is a matrix $W'_0$ with $W'_0(\kappa g^s)=F^s$ and $W_0'^\top(\kappa u^r)=V^r$ for the new $V^r$. As $\varphi'$ is zero at the inputs of silent units, (7) holds. So $\mathcal{S}$ belongs to a twin.

**Part 2.** *The set $\mathcal{R}$.* Take a layer $l\le L-2$ and one of the $M$ passes $r$. Draw units of the layer independently with equal probabilities. Consider the lists $(g_j^s)_{s\ne r}$ in $\mathbb{R}^{D-1}$ of those drawn units $j$ that are silent in $r$. While they do not span $\mathbb{R}^{D-1}$, there are numbers $a_s$, not all zero, with $\sum_{s\ne r}a_sg_j^s=0$ for all of them. So by the choice of $\gamma$ the next draw makes the span larger with a probability of at least $\gamma$. After $\lceil2D/\gamma\rceil$ draws the lists fail to span $\mathbb{R}^{D-1}$ at most with the probability that this number of coins, with the probability $\gamma$ of heads, shows heads at most $D-2$ times. The mean number of heads is at least $2D$. By Chernoff's bound the probability of at most half of the mean is at most $\exp(-2D/8)=\exp(-D/4)$. For $D\ge9$ this is less than $\frac1D\le\frac1M$. So with positive probability the lists span $\mathbb{R}^{D-1}$ for all $M$ passes $r$. Take such units for each $l\le L-2$.

Then (a) holds with $\mathcal{P}_r=\{r\}$, because $g_j^r=0$ at the units that are silent in $r$. The lists $g^s$ are independent on these units: let $\sum_sa_sg^s=0$. By (a) for one of the $M$ passes $r$ only $a_r$ can be different from zero, and by (a) for another one $a_r=0$. For the second half of (b) add $M$ units of layer $l+1$ on which the $M$ independent lists $u^r$ stay independent. So $\mathcal{R}$ has at most $(L-2)(M+\lceil2D/\gamma\rceil)$ units, and (2) gives (3).

*Counting $\gamma$.* Let (4) be positive. We show for $l=1,\ldots,L-2$, one after the other: for almost every start with the property in the statement, for all numbers $a_s$ that are not all zero at most $D-2$ units of layer $l$ have $\sum_{s\ne r}a_sg_j^{l,s}=0$ although they are not silent in some pass $s\ne r$ with $a_s\neq0$. This proves the claim. For take such a pass $s$. The share of the units that are silent in $r$ and not in $s$, minus $\frac{D-2}{m_l}$, is a lower bound for the share of the units that are silent in $r$ and have $\sum_{s\ne r}a_sg_j^{l,s}\ne0$. So this share is at least (4).

Let this be proved for the layers $i<l$. Then the lists $g^{i,s}$, $s=1,\ldots,D$, are linearly independent for each $i<l$, by the argument above for the units of the whole layer. By the lemma on free inputs below it is enough that the claim holds for almost all lists $h^{l,s}$. Fix which units are silent in which passes, a set $\mathcal{T}$ of passes $s\ne r$, and $D-1$ units that are not silent in some pass of $\mathcal{T}$. Consider the points that consist of numbers $a_s\ne0$ for $s\in\mathcal{T}$, up to a common factor, and of the inputs $h_j^{l,s}$ of these units, with $\sum_{s\in\mathcal{T}}a_sg_j^{l,s}=0$ for all these units. For each unit this is one equation. It contains an input $h_j^{l,s}>0$ with the factor $a_s\ne0$, so its derivative in the inputs of this unit is not zero. So these points form a manifold whose dimension is that of the inputs plus $\lvert\mathcal{T}\rvert-1-(D-1)$. As $\lvert\mathcal{T}\rvert\le D-1$, this is less than the number of the inputs. So the inputs for which such numbers $a_s$ exist form a set of measure zero. There are finitely many choices of $\mathcal{T}$, of the units and of the silent units.

**A lemma on free inputs.** Fix $l\le L-2$. Let $\omega$ be the list of the start of the matrices behind layer $l$ and of the biases behind layer $l$, and $\Xi=(h^{l,s})_s$ the inputs of layer $l$ in all passes. *Consider the starts for which $\varphi$ is twice continuously differentiable near every input of a hidden unit in the run, and for which the lists $g^{i,s}$, $s=1,\ldots,D$, are linearly independent for each $i<l$. Near such a start $(\Xi,\omega)$ is a continuously differentiable function of the start, and its derivative is onto.* So if the points $(\Xi,\omega)$ with some property form a set of measure zero, then so do these starts with this property.

The run is made by functions that are continuously differentiable near the start. This is the first claim. For the second let $(\Xi(\tau),\omega(\tau))$ be a continuously differentiable curve through the given point at $\tau=0$. We show that it belongs to a curve of starts. The biases up to layer $l$ stay as they are at the start, and the inputs $h^{i,s}$ of the layers $i<l$ and the activations $g^{i,s}$ stay as they are in all passes. From $\Xi(\tau)$ and $\omega(\tau)$ one can compute all that happens behind layer $l$ in the run, and $v^{l,r}(\tau)$ and $u^{l,r}(\tau)=\varphi'(h^{l,r})\,v^{l,r}$. From these derivatives follow the biases $b^{l,s}(\tau)$ of layer $l$ in all passes. Let $G$ be the matrix with the columns $g^{l-1,s}$, or the inputs of the passes for $l=1$. The start $W_0(\tau)$ of the matrix to layer $l$ has to satisfy $W_s(\tau)\,g^{l-1,s}=h^{l,s}(\tau)-b^{l,s}(\tau)$ with (5) for this layer. This says that $W_0(\tau)\,G$ is a given matrix $Y(\tau)$, which is continuously differentiable in $\tau$ and for $\tau=0$ is $W_0G$. The columns of $G$ are independent, so $G^+G$ is the identity, and $W_0(\tau)=W_0+(Y(\tau)-W_0G)\,G^+$ is a solution. It gives $W_r(\tau)$ and $v^{l-1,r}(\tau)$, and so $u^{l-1,r}(\tau)$. Now the matrix to layer $l-1$ is found in the same way, and so on down to the first one. The curve of starts has runs with the inputs $\Xi(\tau)$. The last claim is true because a map with a derivative that is onto is a projection in suitable coordinates near each point, and countably many such neighbourhoods cover all these starts.

**Part 3.** Fix $l\le L-2$ and use the notation of the first step. All that is in (6) is a function of $\Xi$ and $\omega$. By the lemma we have to show that the points $(\Xi,\omega)$ for which the lists $g^s$ are independent and a twin of too small a size exists have measure zero. There are finitely many sets $\mathcal{S}_l$ and $\mathcal{S}_{l+1}$. Fix them, and let $\mathcal{S}_l$ have $\rho$ units and $\mathcal{S}_{l+1}$ $N\ge1$ units. The points $(\Xi,\omega)$ for which numbers $\kappa_j>0$ with (7) exist form the projection of a Borel set. So this set is measurable. By Fubini's theorem it has measure zero if this is so in some of the coordinates, for almost all fixed values of the others. We use this here and in part 4. Fix $\Xi$. The numbers $\xi^s_k=(W_0g^s)_k$ for all $s$ and all $k\in\mathcal{S}_{l+1}$ are free coordinates, because the $g^s$ are independent. By (5) $z^s=\alpha_sW_0g^s-\sum_{r'}\beta_{r's}\langle g^{r'},g^s\rangle u^{r'}$, so (6) is

$$F_k^s=\kappa_k\Bigl(\xi_k^s+\frac1{\alpha_s}\sum_{r'}\beta_{r's}\bigl(\langle g^{r'},g^s\rangle_\kappa-\langle g^{r'},g^s\rangle\bigr)u_k^{r'}\Bigr).\tag{10}$$

Only passes $r'$ of earlier steps than that of $s$ appear, and $u^{r'}$ depends only on the $\xi^{s'}$ of the passes $s'$ up to the step of $r'$. So for fixed $\kappa_j$ on $\mathcal{S}_l$ the map from the numbers $\xi_k^s$ to the numbers $F_k^s/\kappa_k$ has a triangular derivative with ones on the diagonal, if the passes are ordered by their steps. This derivative is onto.

Let $\rho<D$. The $D$ lists $g^s$ on the $\rho$ units of $\mathcal{S}_l$ satisfy at least $D-\rho$ independent relations $\sum_sa_sg_j^s=0$. The same relations hold between the lists $\kappa g^s$, and by (7) between the $F^s$. For $D-\rho$ of them these are $N(D-\rho)$ equations for the numbers $F_k^s/\kappa_k$. By what was shown, the points that consist of $\kappa_j$ on $\mathcal{S}_l$ and all $\xi_k^s$ and satisfy them form a manifold of the dimension $\rho+ND-N(D-\rho)=\rho+N\rho$. If this is less than $ND$, its projection to the coordinates $\xi_k^s$ has measure zero. So for almost all points $(\Xi,\omega)$ a twin with these units exists only if $\rho\,(N+1)\ge ND$. As $N\ge1$, this is at least $\frac D2$.

**Part 4.** Suppose that $\mathcal{S}_l$ has $\rho$ units and $\mathcal{S}_{l+1}$ $N\ge1$ units with $\rho+N<DM$. Fix $\Xi$. Let $G$ be the matrix with the columns $g^s$ on all units of layer $l$. Write $W_0=W_0GG^++E$ with $EG=0$. The inputs of layer $l+1$, and all that happens behind it, depend on $W_0G$, on the $g^s$ and on the rest of $\omega$, but not on $E$. By (5) $v^r=\alpha_rW_0^\top u^r-\sum_{r'}\beta_{r'r}\langle u^{r'},u^r\rangle g^{r'}$. So in (9) $E$ appears only in the terms

$$\sum_{j\in\mathcal{S}_l}\kappa_j^2\,(E^\top u^r)_j\,g_j^s .\tag{11}$$

*These numbers are free up to the relations between the $g^s$ on $\mathcal{S}_l$.* Let numbers $C_{rs}$ satisfy $\sum_{r,s}C_{rs}\sum_{j\in\mathcal{S}_l}\kappa_j^2(E^\top u^r)_jg_j^s=0$ for all $E$ with $EG=0$. Let $\psi^r$ be the list with the entries $\kappa_j^2\sum_sC_{rs}g_j^s$ on $\mathcal{S}_l$ and zero on the other units of the layer. Take $E=\zeta\,\upsilon^\top$ with a list $\upsilon$ that is orthogonal to all $g^s$. This gives $\sum_r\langle u^r,\zeta\rangle\langle\psi^r,\upsilon\rangle=0$. The $u^r$ are independent, so $\zeta$ can be chosen such that $\langle u^r,\zeta\rangle$ is one for one $r$ and zero for the others. So each $\psi^r$ is orthogonal to all such $\upsilon$ and is a linear combination of the $g^s$. This combination is zero on all units outside of $\mathcal{S}_l$. There the $g^s$ are independent, because $\mathcal{S}_l$ has less than $DM$ units. So $\psi^r=0$, and $\sum_sC_{rs}g_j^s=0$ on $\mathcal{S}_l$ for each $r$. If the $g^s$ have the rank $q$ on $\mathcal{S}_l$, then by the usual count of dimensions the numbers (11) fill a space of the dimension $Mq$. It is the same for all $\kappa_j>0$. For almost all $\Xi$ the rank $q$ is the smaller one of $\rho$ and $D$ for all choices of $\mathcal{S}_l$, because $\varphi$ is a local change of coordinates in each entry of $\Xi$.

As $\varphi'$ is not zero at any input, (7) holds for all units $j$. So a twin satisfies $\Delta_{rs}=\langle W_0'^\top(\kappa u^r),\kappa g^s\rangle-\langle\kappa u^r,W'_0(\kappa g^s)\rangle=0$ for all $M$ passes $r$ and all $D$ passes $s$.

*If $\rho\ge D$,* then $q=D$. Fix the rest of $\omega$ and $W_0G$. The $DM$ equations $\Delta_{rs}=0$ have a derivative in $E$ that is onto, for all $\kappa_j>0$. So the points that consist of the $\kappa_j$ on both sets and of $E$ and satisfy them form a manifold with the dimension of the space of all $E$ plus $\rho+N-DM$. Its projection to $E$ has measure zero.

*If $\rho<D$,* then $q=\rho$. As in part 3 a twin satisfies $N(D-\rho)$ equations for the numbers $F_k^s/\kappa_k$. They do not contain $E$, and their derivative in the $\xi_k^s$ is onto. In addition it satisfies $\Delta_{rs}=0$. Take from these $M\rho$ linear combinations whose derivative in $E$ is onto. By what was shown the same ones can be taken for all $\kappa_j$. Together these are $N(D-\rho)+M\rho$ equations with a derivative in $E$ and the $\xi_k^s$ that is onto. For $\rho\ge1$ their number is at least $N+2\rho$, and for $\rho=0$ it is $ND$. In both cases it is larger than the number $\rho+N$ of the unknown $\kappa_j$. So again the points for which such numbers exist have measure zero, now in the space of $E$ and the $\xi_k^s$.

In both cases the points $(\Xi,\omega)$ with such a twin have measure zero, and the lemma on free inputs gives the claim.

*Such starts exist.* The three properties stay true under small changes of the start, the learning rates and the decay. So one start is enough for which they hold with learning rates and decay zero. There all passes meet the same weights. Let $\mathcal{G}$ be the open set of the points near which $\varphi$ is twice continuously differentiable with a derivative that is not zero. All others are isolated. We take the biases of the layers up to $l+1$ as zero. The inputs of the passes are independent, so the first matrix can be chosen such that the inputs of layer one are any given numbers. If the $g^{i,s}$ are independent, the same is true for the inputs of layer $i+1$. For $i\le l$ choose $\vartheta,\vartheta'$ in $\mathcal{G}$ with $\varphi(\vartheta)\ne\varphi(\vartheta')$ and $\varphi(\vartheta)+(D-1)\,\varphi(\vartheta')\ne0$. Take groups of $D$ units in which the unit $j$ has the input $\vartheta$ in the pass $j$ and $\vartheta'$ in the others. On such a group the lists $g^{i,s}$ are the columns of a matrix with the determinant $(\varphi(\vartheta)-\varphi(\vartheta'))^{D-1}(\varphi(\vartheta)+(D-1)\varphi(\vartheta'))\ne0$. With $DM+1$ groups one group is complete if any $DM$ units are left out. All further units can have the input $\vartheta$.

In layer $l+1$ take points $\vartheta,\vartheta'$ in $\mathcal{G}$ with $\varphi'(\vartheta)\ne\varphi'(\vartheta')$. They exist, for otherwise the continuous function $\varphi$ would be affine. Number the $M$ passes by $r=1,\ldots,M$. For $k=1,\ldots,M$ let the unit $k$ have the input $\vartheta$ in the passes $r\le k$ and $\vartheta'$ in all others. The further units have the input $\vartheta$. The matrix of the numbers $\varphi'(h_k^{l+1,r})$ with $k,r\le M$ has the determinant $\varphi'(\vartheta)\,(\varphi'(\vartheta)-\varphi'(\vartheta'))^{M-1}\ne0$. Behind layer $l+1$ let all entries of the matrices to hidden layers be a number $\varepsilon>0$ and all biases of hidden units be $\vartheta$. Let the matrix to the outputs have the same column $\varepsilon\chi$ for each unit, and let the outputs have the biases $b$. Then $v^{l+1,r}_k$ is the same number for all $k$. For $\varepsilon\to0$ all predictions tend to $b$. The derivative of the loss with respect to the prediction in the pass $r$ tends to its value $\delta^r$ at the prediction $b$. Up to a positive power of $\varepsilon$ and a factor that tends to a number different from zero, $v_k^{l+1,r}$ is a number that tends to $\langle\chi,\delta^r\rangle$. For the squared loss choose $b$ different from all targets. For the cross-entropy loss with two or more classes and for the logistic loss with one output $\delta^r$ is never zero, because the predicted probability of the label is less than one. So there is a $\chi$ with $\langle\chi,\delta^r\rangle\ne0$ for all $r$, and for small $\varepsilon$ the lists $u^{l+1,r}=\varphi'(h^{l+1,r})\,v^{l+1,r}$ are independent on the first $M$ units. All inputs of hidden units are in $\mathcal{G}$ for small $\varepsilon$. $\square$

> [!notation]
> - $z^s$ — the input of layer $l+1$ in the pass $s$ without the bias.
> - $v^r$ — the product of the transposed matrix and $u^r$. $v^{l,r}$ is the one for the matrix behind layer $l$.
> - $\alpha_s$, $\beta_{r's}$ — the factors of the start and of the products from earlier passes in $W_s$. Here $r'$ is one of the $M$ passes.
> - $\mathcal{S}$ — the hidden units of the twin. $\mathcal{S}_l$ are those in layer $l$.
> - $F^s$, $V^r$ — what the new matrix and its transpose have to give.
> - $\Delta_{rs}$ — the difference of two inner products that have to be equal.
> - $\psi$ — a list of numbers on units, with entries $\psi_j$. In part 4 there is one, $\psi^r$, for each pass $r$.
> - $\mathcal{T}$ — a set of passes.
> - $\Xi$ — the inputs of layer $l$ in all passes.
> - $\omega$ — the start of the matrices and biases behind layer $l$.
> - $\tau$ — the parameter of a curve.
> - $G$ — a matrix with the activations of a layer in all passes as columns. $G^+$ is its pseudoinverse.
> - $Y$ — the product of the matrix of the start and $G$.
> - $\rho$ — the number of units of the twin in layer $l$.
> - $\xi_k^s$ — the entries of $W_0g^s$.
> - $E$ — the part of $W_0$ that is zero on all $g^s$.
> - $C_{rs}$ — any numbers.
> - $\zeta$, $\upsilon$ — lists on the units of layer $l+1$ and of layer $l$.
> - $q$ — the rank of the $g^s$ on $\mathcal{S}_l$.
> - $\mathcal{G}$ — the points near which the activation is smooth with a derivative that is not zero.
> - $\vartheta$ — a point of it, and $\vartheta'$ another one.
> - $\varepsilon$ — a small positive number.
> - $\chi$ — a list of $c$ numbers.
> - $\delta^r$ — the derivative of the loss with respect to the prediction.

## Remarks

- **Where the square comes from.** The new matrix has to give the right forward products for $D$ passes and the right backward products for $M$ passes. Both sets of equations determine the $DM$ inner products $\langle\kappa u^r,W'_0(\kappa g^s)\rangle$, so there are $DM$ conditions that contain only the factors $\kappa_j$. Each unit brings one factor. So about $DM$ units are needed. A silent unit of a ReLU network accepts any value in the backward product, because its derivative is zero in any case. If there are enough silent units, they take up the differences. Only the $M$ conditions with $r=s$ are left for each matrix, because a unit that is silent in $r$ has the activation zero in $r$ and cannot change the inner product with $g^r$.
- **What it means for ReLU networks.** As long as $\gamma$ stays the same, each processed example that trains the network costs $\frac2\gamma+2$ units in (3) for each matrix between hidden layers and $c$ units for the outputs. Each input of a test set whose predictions have to stay the same costs $\frac2\gamma$ and $c$ units. On the page on narrow networks the cost of an example grows with the length of the run. But $\gamma$ is at most the least share in (4). It is small if two inputs are much alike, and it can fall when examples are added. Formula (4) can be used only if there are at most as many passes as entries in an input, and if the layers are wider than $D$ divided by the least share. Each use of an example in each epoch counts. For $10^5$ processed examples and $\gamma=\frac1{10}$ (3) is more than two million units for each matrix. So the result says how the number of units grows with the run. It does not give small networks for long runs.
- **The share $\gamma$ is an angle.** Let the weights of a unit of the first layer have a distribution that is the same in all directions, and no bias. The probability that the unit is silent on $x_r$ and not on $x_s$ is the angle between the two inputs divided by $2\pi$. So for a wide first layer without biases near its start the least share in (4) is about the smallest angle between two inputs divided by $2\pi$. With two hidden layers this is also about the largest $\gamma$ that (4) allows, if $D$ is small against the width. In deeper layers the activations of two inputs have a smaller angle than the inputs, and the training can make the shares smaller too.
- **Repeated examples.** Formula (4) is proved only for runs in which each example is used once. If $r$ and $s$ are two passes with the same example, and no unit changes its sign on it between them, all units that are silent in $r$ are silent in $s$. Then (a) fails with $\mathcal{P}_r=\{r\}$. One can try to put into $\mathcal{P}_r$ all passes with the same example as $r$. If $n$ examples are used $K$ times each, the last term in (1) is then at most $2(L-2)\,nK^2$, in place of $2(L-2)\,n^2K^2$ for the sets of all passes. We do not show how large $\mathcal{R}$ has to be for (a) and (b) in this case.
- **The matrices are larger and amplify rounding errors.** The free entries solve a system of linear equations. If $\mathcal{R}$ has few more units than equations, the solution can be large. In the runs with the ReLU the largest singular value of the first new matrix is $1$ to $12$ times that of the wide network. The page on narrow networks also has a version in which no singular value of the new matrices is larger than the old one. The bound on the number of units there grows with the square of the run also for the ReLU. We do not know whether the square is needed for this version.
- **What the lower bounds do not say.** They are about networks whose units repeat the inputs and derivatives of units of the wide network. They do not exclude a smaller network with the same predictions whose units do something else. For the ReLU the definition of a twin also asks that a silent unit repeats its negative input, although nothing in the network depends on this number. Part 3 needs this. If silent units may have any other input that is not positive, there can be smaller networks: in a test a run with $D=12$ was repeated with $5$ units in the first hidden layer, with all activations, derivatives and predictions. That such inputs are free is used in [[lanzillotta2026flat]]. For the ReLU, SGD without weight decay and linearly independent inputs that are used once each the page on narrow networks gives a network with the same predictions that has one unit for each example in each hidden layer. This is less than (3), but not less than the bound of part 3. For $\varphi(h)=h$ one can see that other networks can be smaller. Part 4 can hold there too, for example if each step uses one example. But a network whose units are linear combinations of the units of the wide one does the same run with at most $D+M$ units in each hidden layer. It is not a twin in the sense of this page. The part "Such starts exist" does not treat affine activations.
- **It is a statement about existence.** As on the page on narrow networks the twin is chosen with knowledge of the whole run. On inputs that are not among the $D$ passes the two networks can differ.
- **Experiment.** ReLU networks with two hidden layers of $2000$ units each were trained by SGD with momentum and weight decay on $12$, $24$, $48$ and $96$ examples, each used once, and then applied to $5$ other inputs. We gave the twins $5$ random units in each hidden layer for each pass. These are $170$, $290$, $530$ and $1010$ units. A draw of units was replaced if the program found no factors for it, and $1$ to $9$ draws were needed. Trained by themselves, the twins have the same predictions in all passes up to $2\cdot10^{-14}$. The largest change of a prediction by the training is $0.4$ to $1$. So this number of units was enough here. It is not the least one. The least share in (4) falls from $0.19$ to $0.10$. So the bound (3) with (4) grows faster than the run: it is $233$, $589$, $1458$ and $4216$. The bound (1) with all passes in each $\mathcal{P}_r$ is $454$, $1474$, $5242$ and $19690$. The wide network has $4000$ units. So (3) says nothing for $96$ examples, and (1) says nothing for $48$ and $96$. A network with three hidden layers of $1000$ units and $24$ examples has a twin with $435$ units. With $12$ examples that are used $4$ times each a twin with $530$ units is still exact up to $10^{-12}$. With $6$ examples that are used $4$ times each and a small learning rate a twin with $800$ units was made with all passes of the same example in $\mathcal{P}_r$. For the leaky ReLU with the slope $0.1$ and $24$ examples a network with $290$ units whose factors satisfy only the equations with $s=r$ is wrong by $0.2$. By part 4 a twin needs at least $696$ units there if its conditions hold. With all passes in each $\mathcal{P}_r$ a twin with $800$ units repeats a run with $8$ examples. By (1) $242$ units are enough for it, but the program works with random units and needs more.

## What is known

- **Runs.** For two ReLU layers without biases, full batches and the squared loss [[guo2026how]] keep all units that change their activation pattern in the run, and a few for each other pattern (Proposition B.5). There is no matrix between hidden layers.
- **Minima.** With weight decay and homogeneous activations, widths of the order $n^2$ are enough for $n$ examples ([[jacot2022feature]], Proposition 7; [[shenouda2024variation]], Theorem 10). At such minima the square can be necessary for the ReLU too: there are data for which a network with two layers and no biases needs at least $\frac14n^2$ units ([[jacot2022feature]], Section 4.2).
- **Silent units as freedom.** Where a ReLU unit is silent, small changes of its incoming weights have no effect ([[lanzillotta2026flat]], Section 3.3). Here its value in the backward pass is free. A condition like (a), for derivatives, lets [[dimitrov2024spear]] recover a batch from its gradient (Theorem 3.3).
- **Tools.** The condition that all $\Delta_{rs}$ are zero goes back to Penrose ([[wang2025comprehensive]], Theorem 1). Lower bounds from a count of dimensions are standard for moment problems ([[didio2018multidimensional]], Theorem 27).
- **What is new here**, as far as we could find: the linear count for the ReLU with several hidden layers, and the two lower bounds. The search covered machine learning and moment problems, and it can have missed something.
