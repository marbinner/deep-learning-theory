---
type: model
summary: "Data labelled by a fixed network, so that generalization error can be computed exactly."
home: "[[Model systems]]"
prerequisites: ["[[Two-layer network]]", "[[Statistical mechanics of learning]]"]
frameworks: ["[[Statistical mechanics of learning]]"]
explains: []
review: draft
---

> [!claim]
> In a teacher-student setup the labels come from a fixed teacher network, so the error of the student against that teacher is a quantity one can compute, and in the high-dimensional limit in which the model is solved it is fixed by a few overlaps between the weights of the two networks and within each of them.

The **teacher-student setup** is the model system in which the target function is itself a network, held fixed, and the learner is another network trained on the labels the first one produces. It is the setting statistical mechanics of learning uses to compute generalisation error rather than bound it: the target is known, the sample is generated from it, and the error is measured against it, so the estimation error of the student is separated from any noise in the labels. Both the target and the learner are small enough to be described by a few macroscopic quantities, and that is what makes the model solvable.

There is no interactive figure of this wiki that plots the quantities of this model, so the page shows none.

## Definition

![[Teacher-student setup (definition)]]

The definition fixes only the shape of the problem: one fixed function gives the labels, another is trained on them. The teacher may be a perceptron, a two-layer network or any other fixed function, and it need not lie in the class the student can represent. When it does, the setup is **realizable** and the smallest error the student class allows is zero; when it does not, part of the error cannot be removed by training. The quantity the setup is built around is the error against the teacher, not against the noisy labels.

![[Teacher-student generalisation error]]

The distinction matters: a student that predicts the teacher exactly has zero teacher-student error even when the labels it was trained on were noisy, whereas its error against the noisy labels does not vanish. For the squared loss the error against the noisy labels is the teacher-student error plus half the variance of the label noise, which the model can therefore leave out of the analysis.

The two sources this page rests on use two instances. [[goldt2020dynamics]] take a two-layer teacher and a two-layer student trained by online SGD, in the limit where the input dimension grows and the widths stay finite, and let the student have more hidden units than the teacher (Section 1). [[cornacchia2022learning]] take a single-layer multi-class teacher and a student of the same single-layer form, with standard Gaussian inputs, in the limit where the sample and the dimension grow together (Section 1). The first makes the number of superfluous units a controlled quantity; the second makes the ratio of samples to dimension the control.

## Why theory uses it

- **The target is known exactly.** Because the teacher is a fixed function, the sample is generated from a known target and the error is measured against it. When the teacher lies in the class the student can represent, the smallest error the class allows is zero, and what remains is whether the training rule reaches it: [[goldt2020dynamics]] find that SGD does not always find the solution with the lowest generalisation error in finite time (Section 3). A result about a teacher the student can represent is therefore a statement about optimisation and about the training rule, not about the approximation error of the student class.
- **Over-parameterisation has a definition.** The student may have more hidden units than the teacher, so the number of superfluous units $L_1 = K_1 - M$ is a precise measure of how much larger the learner is than the function it must learn. [[goldt2020dynamics]] argue that this measure is cleaner than comparing parameters with samples for a non-linear model (Introduction).
- **The error collapses to a few numbers.** In the high-dimensional limit the local fields of the units — the pre-activations of the student and the teacher — are jointly Gaussian, and their joint law is fixed by the overlaps between student and teacher weights and by the overlaps of the weights within each network. The generalisation error is then a function of those overlaps, and the training dynamics is a closed system of equations for them.

> [!example] The smallest case
> Let the teacher be a linear function $f^\star(x) = {w^\star}^\top x$ and the student $f(x;\theta) = w^\top x$, with inputs of covariance $I_d$. Then the [[Teacher-student generalisation error|teacher-student generalisation error]] is
>
> $$\varepsilon = \frac{1}{2}\mathbb{E}_x\left[\left((w - w^\star)^\top x\right)^2\right] = \frac{1}{2}\lVert w - w^\star\rVert^2 .$$
>
> In this case the whole problem is a quadratic one in the distance between two weight vectors, and training moves the student's weight vector towards the teacher's. A non-linear teacher makes the error a non-quadratic function of the student's parameters, which is why the model becomes interesting at one hidden layer.

## What it reproduces

**The learning dynamics is exact in the large input dimension.** For a two-layer student trained by online SGD on teacher data, [[goldt2020dynamics]] prove that the expected trajectory of the overlaps follows a closed system of ordinary differential equations, and that in expectation the finite network stays within a distance of that trajectory that vanishes as the input dimension grows (Theorem 1.1). The final generalisation error is read off at the end of the trajectory.

![[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]

This is the result that turns the model into a computation: the stochastic training of a network with thousands of weights is replaced, in the limit, by a handful of equations, and [[goldt2020dynamics]] check the replacement against a single SGD run in their Figure 1b. The same paper uses the equations to compute the final error for students larger than their teacher.

**Extra hidden units cost error when only the hidden layer is trained.** In a soft committee machine, whose second layer is fixed at one, [[goldt2020dynamics]] find that the asymptotic error of a sigmoidal student grows linearly with the number of student units beyond the teacher's, to first order in the learning rate and in the noise variance (Section 2).

![[The generalisation error of a soft committee machine grows linearly with the number of superfluous hidden units]]

The interpretation in [[goldt2020dynamics]] is that a student unit with no teacher unit to specialise to instead fits the noise: it has no signal to learn, so the fluctuations of the output noise pass through it into the error (Section 2). The paper reports that the same linear growth is found experimentally for ReLU students, and that training both layers changes the behaviour: sigmoidal students then improve with size, with an error that falls like the inverse of the number of units when the teacher has a single hidden unit (Section 3).

**A classification analogue is solved in the proportional limit.** [[cornacchia2022learning]] prove the same reduction to overlaps for a multi-class perceptron trained by ridge-regularised empirical risk minimisation, where the generalisation error is a misclassification rate (Corollary 2.2).

![[The generalisation error of the teacher-student perceptron depends only on the overlaps]]

[[cornacchia2022learning]] then evaluate the resulting equations for three classes. They report that, with a Gaussian teacher, the Bayes-optimal error falls as the inverse of the sample complexity while empirical risk minimisation at a fixed ridge penalty falls only as its inverse square root, and that cross-entropy with an optimised penalty comes close to the Bayes-optimal curve (Section 4).

## What it leaves out

- **Depth.** Every statement on this page is about one hidden layer or none. Nothing follows for a deep student from the two-layer dynamics: the closed equations are written for a finite number of hidden units in one layer, and a deep network has a different state to describe.
- **Width and dimension.** The solvable limits differ: the input dimension grows with the widths fixed in [[goldt2020dynamics]], while in [[cornacchia2022learning]] the sample and the input dimension grow together at a fixed ratio. A network whose width grows with the sample is outside both, so the model says nothing about the infinite-width limits in which kernel behaviour appears.
- **Real data and real targets.** The inputs are standard Gaussian in both sources, and the teacher is a network of the same family as the student (two-layer in one, a perceptron in the other). [[goldt2020dynamics]] report that replacing Gaussian inputs with MNIST images leaves the error-versus-size curve unchanged in their experiments (Section 2), but that is a check of robustness, not a theorem about image data.
- **The training rule in general.** The results are for one-pass SGD or for the exact minimiser of a convex objective. [[goldt2020dynamics]] find that the final error depends on the activation and on which layers are trained, with the same algorithm, and conclude that the generalisation of these networks goes beyond the properties of SGD alone (Introduction); the model does not by itself predict which solution a different optimizer would find.
- **Realistic over-parameterisation.** Over-parameterisation is measured as more hidden units than the teacher, not as more parameters than samples, and the sources do not claim that the two notions coincide for non-linear networks. The gap between this controlled notion and the over-parameterisation of practice is part of what the model leaves open.

## See also

- [[Committee machine]] — the network whose second layer is fixed, the setting of the linear-growth result.
- [[Two-layer network]] — the architecture both statements in the two-layer case are about.
- [[Statistical mechanics of learning]] — the framework of order parameters that makes the model solvable.
- [[Online learning dynamics in teacher-student models]] — the closed equations for one-pass SGD, with plateaus and specialisation.
- [[Perceptron]] — the single-unit model that the multi-class perceptron generalises.
