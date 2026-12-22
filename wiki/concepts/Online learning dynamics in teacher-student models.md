---
type: concept
summary: "One-pass SGD on a two-layer student learning from a teacher reduces to closed equations for the overlaps between their weights, whose solutions show plateaus, specialisation and a final error that can grow or fall with the student's size."
home: "[[Training dynamics]]"
prerequisites: ["[[Stochastic gradient descent]]"]
frameworks: ["[[Statistical mechanics of learning]]"]
models: ["[[Teacher-student setup]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> When a two-layer student is trained on a stream of fresh examples labelled by a teacher network, the average trajectory reduces to closed equations for the overlaps between student and teacher weights, and these equations show long plateaus followed by specialisation, and a final generalisation error whose dependence on the student's size changes with which layer is trained.

**Online learning** is training in which each example is used once and then discarded, so that every step sees a fresh draw from the data distribution. That makes the state of the network and the next example independent, and it is what allows the average over the data to be carried out exactly at every step. In the teacher-student setting the labels come from a fixed network, so the generalisation error is computable, and the whole learning trajectory of a two-layer network turns out to be a function of a few overlaps between its hidden weights and the teacher's. [[goldt2020dynamics]] prove that in the limit of large input dimension with finitely many hidden units this description is exact, and [[inoue2003online]] analyse the same construction for a soft committee machine, where they show that the plateau of the learning curve forms around a saddle of the order-parameter equations and that it lengthens as the teacher's hidden units become more correlated.

## Intuition

The student's output depends on the input only through the local fields of its hidden units, $w_i^\top x/\sqrt{N}$, and the teacher's output through the fields of its units, $w_m^{\star\top}x/\sqrt{N}$. With standard Gaussian inputs the whole vector of local fields is jointly Gaussian, and its covariance is exactly the matrix of [[Order parameters of a teacher-student model|order parameters]]: the overlaps $q_{ik}=w_i^\top w_k/N$ among student units, $r_{in}=w_i^\top w_n^\star/N$ between student and teacher, and $\tau_{nm}=w_n^{\star\top}w_m^\star/N$ among teacher units. Hence every average over the input — the generalisation error and the mean change of each order parameter in one step — is a function of the order parameters and the second-layer weights alone ([[goldt2020dynamics]], Appendix B.1 for the error and B.2 for the change).

Averaging the update over the example at each step therefore gives a closed system of ordinary differential equations for $q$, $r$ and the second-layer weights $v$, with the number of equations set by the widths rather than by the input dimension; when the second layer is held fixed, $v$ does not move and the equations are for $q$ and $r$ alone. The input dimension $N$ enters only through the time scale: one step changes an overlap by $1/N$, so time is counted in examples seen divided by $N$, and the number of examples needed to converge grows with $N$. [[goldt2020dynamics]] show that in this limit the expected distance of the stochastic state from the solution of the equations is at most of order $1/\sqrt{N}$, uniformly over any finite time interval (Section 1, Theorem 1.1). [[inoue2003online]] give the same construction for the soft committee machine, and their equations for the overlaps are the ones this page works with.

The plateau follows from a symmetry. The student's hidden units are exchangeable: if two of them have the same weights, a permutation of the two leaves the network unchanged, and the gradient of the loss along the direction that separates them vanishes. In a student with as many units as the teacher, the point where every student unit has the same overlap with every teacher unit is therefore a stationary point of the equations. It is not a minimum: the error there is higher than after the units separate. The student approaches it, and stays near it while the near-symmetry is slowly broken, until the units specialise. [[inoue2003online]] identify the saddle explicitly and compute the rate at which the student leaves it.

> [!notation]
> - $M$ — the number of hidden units of the teacher.
> - $w_m^\star$ — the weight vector of the $m$-th teacher unit.
> - $\tau_{nm}$ — the overlap $w_n^{\star\top} w_m^\star/N$ of two teacher units.

## The smallest model that shows it

Take a [[soft committee machine (definition)|soft committee machine]] with two student units and two teacher units, $K_1=M=2$, the erf activation, and a symmetric initial condition in which the two student units have the same norm and the same overlaps with the teacher. The state is then four numbers, $q_{11}=q_{22}$, $q_{12}$, $r_{11}=r_{22}$ and $r_{12}$, and the symmetry between the two student units is preserved by the equations. [[inoue2003online]] solve for the stationary point around which the plateau forms: it lies at

$$q_{11}=q_{12}=\frac{\tau_{11}+\tau_{12}}{\tau_{11}-\tau_{12}+2},\qquad r_{11}=r_{12}=\frac{\tau_{11}+\tau_{12}}{\sqrt{2(\tau_{11}-\tau_{12}+2)}} ,$$

with $\tau_{12}$ the overlap of the two teacher weight vectors and $\tau_{11}=\tau_{22}$ their squared norms (Section V, Eq. (80)). At this point the two student units are interchangeable and the network has not yet committed to one teacher unit per student unit ([[inoue2003online]], Section V).

The escape from the saddle is what the plateau measures. The source computes the angular velocity at which the two student weight vectors separate near this point and finds that it is proportional to the small angle between them and to $\sin^2\kappa$, where $\kappa$ is the angle between the teacher weight vectors; the smaller $\kappa$ is, the slower the escape, the longer the plateau. With natural gradient descent the same calculation gives an angular velocity proportional to the reciprocal of that angle, so the saddle repels the student instead of trapping it ([[inoue2003online]], Section V, Eqs. (83) and (84)).

This model shows the plateau and the specialisation, but not the effect of over-parameterisation that the page turns to next: with $K_1=M$ there are no superfluous student units. Adding them is what produces the dependence of the final error on the width that the next section gives ([[goldt2020dynamics]], Section 2).

## Formal statement

The central statement, due to [[goldt2020dynamics]], is that the order-parameter equations describe the trajectory in the limit of large input dimension with fixed width:

![[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]

The theorem fixes the width and the length of time and lets the dimension grow. A later bound says how the error depends on all of them at once.

![[SGD on a two-layer network stays near its limit equations up to an error that grows exponentially with time]]

The bound does not need a large dimension: a small learning rate or a large width will do. Its weak side is time. It grows exponentially, so it says nothing after about $\log d$ units of time, which is order $d \log d$ steps at a learning rate in proportion to the width.

The first thing the equations show is the shape of the learning curve in a soft committee machine: a plateau on which every student unit overlaps every teacher unit equally, then a sharp fall as each unit specialises to one teacher unit ([[goldt2020dynamics]], Section 2).

![[A soft committee machine learns through a plateau before its units specialise]]

The plateau ends at a particular time, and what matters for the final error is the fixed point that follows it. When the student has more hidden units than the teacher, the extra units have no teacher unit to specialise to, and the source computes the final error as a function of their number ([[goldt2020dynamics]], Section 2).

![[The generalisation error of a soft committee machine grows linearly with the number of superfluous hidden units]]

The length of the plateau itself is not fixed: it depends on how similar the teacher's hidden units are to each other, because that similarity sets how slowly the symmetry between the student's units is broken ([[inoue2003online]], Section IV).

![[The plateau of a soft committee machine lengthens as its teacher units become more correlated]]

All of the statements so far are for a student whose second layer is fixed, so that only the hidden layer is trained. Training both layers changes the picture: the extra hidden units become useful rather than harmful, because several of them can average their estimates of the same teacher unit ([[goldt2020dynamics]], Section 3).

![[Training both layers of a sigmoidal student lowers its final generalisation error]]

## Evidence and limits

The exact description is checked against training runs, not only derived. The source compares the generalisation error from the integrated equations with the error of a single run of online SGD, for sigmoidal students of several widths, and reports very good agreement ([[goldt2020dynamics]], Figure 1b); the final-error formula of the soft committee machine is compared with a single run in the same way (Figure 2a). The plateau and the specialisation are visible in both the equations and the runs (Figure 1b).

The result is a limit in the input dimension with finitely many hidden units. It is not a statement about infinite width, and it is not the kernel regime: the source places it against both the mean-field limit and the kernel limit of two-layer networks, which need an infinite hidden layer, and remarks that a very wide hidden layer makes it hard to have a student that is larger than its teacher in a quantified way ([[goldt2020dynamics]], Section 1). Nothing here says that the trajectory of a deep network, or of a two-layer network trained for several passes over a fixed data set, is described by the same equations.

For two special targets the number of teacher units may grow with the dimension, and online training is followed from a random start to the end. If the units apply an even function whose Hermite expansion starts at degree four or higher, [[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights|each teacher unit is learned at a sharp time of its own]]. If they apply the square, the same holds for [[SGD on orthonormal weight matrices follows the gradient-flow risk curve of a wide quadratic teacher|online SGD that keeps the weight vectors orthonormal]]. Neither proof goes through a limit equation for a fixed number of overlaps. With power-law weights of the teacher units, [[The risk of online SGD on a power-law sum of even functions falls as a power of the number of steps until the width stops it|the risk falls as a power of the number of steps]].

Several of the source's extensions are experiments rather than theorems. The linear-in-$L_1$ final error is an expansion in the noise variance and the learning rate; the decay like $1/K_1$ for a sigmoidal student trained on both layers comes from an ansatz for the final order parameters, not from a proof ([[goldt2020dynamics]], Section 3, Eq. (15)). The behaviour of ReLU students is reported from experiments only.

The qualitative picture survives some changes of the setup and not others. The source reports that mini-batches of increasing size lower the final error while keeping its shape as a function of the student's size, that replacing Gaussian inputs by MNIST images leaves the curve unchanged, and that weight decay did not improve the final error in any setup it tried ([[goldt2020dynamics]], Appendix G). With a finite training set and non-linear networks the picture changes: for large training sets the best error is at $K_1=M$, while for a small training set the best error is at $K_1>M$; for linear networks the best error stays at $K_1=1$ (Appendix G.4). The plateau result is stated for $K_1=M=2$, and its source checks the equations against a simulation with $N=1000$ ([[inoue2003online]], Section IV).

## Relation to other ideas

**Deep linear networks.** [[Learning dynamics of deep linear networks]] solves gradient descent on a deep linear network exactly: with whitened inputs and an initialization aligned with the data, each singular mode of the input-output correlation matrix grows along a sigmoid and the modes are learned one after another. The dynamics there is a gradient flow on a fixed data set, and the page describes the plateau as coming from the small initial strength of a mode. The picture on this page is a different one: there the plateau comes from a symmetry between the student's hidden units, and the time is counted in passes over a stream of fresh examples rather than in steps on one data set ([[goldt2020dynamics]], Section 1).

**Lazy training and the mean-field limit.** In the [[Neural tangent kernel|lazy]] regime the network stays close to its linearization at initialization and its features do not move; in the [[Mean-field limit|mean-field]] limit the width grows and features move, described by a flow over the distribution of neurons. The teacher-student description on this page is neither: the width is finite, the input dimension is the large parameter, and the state is a finite set of overlaps that does move. [[goldt2020dynamics]] state the contrast with both limits explicitly (Section 1). The equations for the overlaps reach further than the limit in which they were found. [[arnaboldi2023highdimensional]] show that they hold for a large width as well, with one bound for both cases. For a large width the overlaps between student units can then be left out: [[The risk of a wide two-layer network follows equations for its overlaps with the teacher and one length for each unit|the overlaps with the teacher and one length for each unit are enough]], again for a time that is logarithmic in the width and the dimension.

**Plateaus and abrupt transitions.** The plateau followed by a sharp drop has the shape that [[Abrupt transitions in training]] and the [[Simplicity-to-complexity learning order]] describe: a network that sits at a high error and then improves quickly. Here the source identifies the transition with the breaking of a permutation symmetry and measures the length of the plateau as a function of the teacher's geometry ([[inoue2003online]], Sections IV and V).

**Over-parameterisation.** The contrast between a soft committee machine, whose final error rises with the number of superfluous units, and a sigmoidal student trained on both layers, whose error falls, is a case in which the effect of adding parameters depends on what is trained and on the activation. The source presents it as a dependence of the final error on the student's size at a fixed training procedure, and does not describe it as double descent ([[goldt2020dynamics]], Sections 2 and 3).

**What is still open.** The source finds a range of different final behaviours while keeping the training algorithm fixed and changing only the activation functions and the parts of the network that are trained: sigmoidal students trained on both layers reach a solution in which several units average their estimates of one teacher unit, while ReLU and linear students keep a constant error with the width; the source says that a possible explanation is their lack of specialisation, without which the denoising solution is not possible ([[goldt2020dynamics]], Section 3). It concludes that a full understanding of generalisation even in these simple networks requires the interplay of at least the algorithm, the network architecture and the data set, which it frames as a research programme for the future ([[goldt2020dynamics]], Introduction). For the wider question, see [[Feature learning in deep non-linear networks]].
