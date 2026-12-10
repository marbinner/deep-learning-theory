---
type: foundation
aliases: [Vapnik-Chervonenkis dimension, VC-dimension]
summary: The largest number of points a class of binary functions can label in every possible way, and the bound on uniform convergence that its finiteness gives.
home: "[[Foundations]]"
prerequisites: ["[[Supervised learning setup]]"]
review: draft
---

> [!claim]
> The VC dimension is the largest number of inputs that a class of binary functions can label in every possible way. For binary classification, a class has a finite VC dimension exactly when empirical risk minimization over it is consistent, and the number also gives a bound on the gap between the empirical and the true risk that holds for every distribution.

The **VC dimension** is one number that measures the capacity of a class of binary functions. It is named after Vapnik and Chervonenkis, and it is the most well known of the capacity measures of statistical learning theory ([[vonluxburg2008statistical]], Section 5.6). The idea is combinatorial rather than probabilistic: a class is large if it can label a few inputs in all the ways they can be labelled, and small if there is a number of inputs beyond which some labelling always escapes it. The finiteness of that number is exactly the condition under which empirical risk minimization is consistent, and the number itself gives a bound on the uniform convergence of empirical risks to true risks.

The page defines the VC dimension and the shattering coefficient that it summarizes, works out the dimension of the affine hyperplanes, and states the three facts the rest of the wiki uses: the polynomial growth of the shattering coefficient, the uniform convergence bound, and the consistency characterization.

## Definition

The definition rests on shattering. A set of $n$ inputs is shattered by a class when every one of the $2^n$ ways of labelling the inputs with two labels is realized by some function in the class. The class may realize all of them on some sets of $n$ inputs and fewer on others; the definition of the VC dimension takes the largest $n$ for which some set is shattered.

![[VC dimension (definition)]]

The VC dimension is therefore a worst-case combinatorial quantity. It is a property of the function class alone: no distribution over the inputs or the labels enters, and a class has the same VC dimension whatever the data are. That is the source of both the strength and the weakness of the bounds built on it, which the section on limits returns to.

The number of labelings that the class realizes on $n$ inputs is a finer description than the VC dimension, and it is the quantity that the bounds are written with.

![[Shattering coefficient of a function class]]

The two are tied together: a class has VC dimension at least $n$ exactly when its shattering coefficient at $n$ is $2^n$, the largest value it can take. A class of infinite VC dimension realizes all $2^n$ labelings of some $n$ inputs for every $n$.

## A class whose dimension is known

The affine hyperplanes are the standard example, and they show the definition at work. In the plane, three points that are not collinear are shattered: for each of the eight labelings there is a line with the positive points on one side and the negative points on the other. Four points are not shattered: when they are the corners of a convex quadrilateral, the labelling that puts two opposite corners on one side and the other two on the other cannot be realized by a line, and when one of the four lies inside the triangle of the other three, the labelling that puts it alone on one side cannot.

![[The VC dimension of separating hyperplanes is the input dimension plus one]]

The number of parameters of the class is $d + 1$ here, the same as the VC dimension. That coincidence does not hold in general.

![[Thresholded sine waves on the line have infinite VC dimension]]

The class has a single real parameter, its frequency, and infinite VC dimension: no finite number of points is beyond it. The capacity of a class is therefore not the count of its parameters.

## Facts used in this wiki

The first fact is that a finite VC dimension forces the shattering coefficient to grow only polynomially. This is the combinatorial lemma of Vapnik, Chervonenkis, Sauer and Shelah.

![[Sauer-Shelah lemma]]

The lemma is what makes the VC dimension useful. A class of infinite VC dimension realizes every labelling of some sample of every size, so its shattering coefficient is $2^n$ and grows exponentially; a class of finite VC dimension $v$ has a shattering coefficient bounded by a polynomial of degree $v$. The step from a single number to a polynomial rate is the content of the lemma.

The second fact turns the shattering coefficient into a bound on the gap between the empirical and the true risk.

![[Uniform convergence bound in terms of the shattering coefficient]]

The bound holds for every function in the class at once, so it applies to whatever function the learning algorithm returns, and it holds with the same shattering coefficient for every distribution. The price of that uniformity is the logarithm of the shattering coefficient in the square root: a class whose coefficient grows polynomially gives a gap that closes as $n$ grows, while a class whose coefficient grows like $2^n$ gives a bound that does not close, as the survey notes for the class of all functions ([[vonluxburg2008statistical]], Section 5.4).

The third fact is the characterization of consistency. For binary classification, empirical risk minimization is consistent exactly when the class has finite VC dimension.

![[Empirical risk minimization is consistent if and only if the VC dimension is finite]]

The three facts form one chain: a finite VC dimension gives polynomial growth of the shattering coefficient, that growth makes the uniform convergence bound vanish as the sample grows, and the vanishing bound gives consistency. The converse of the last step is the theorem of Vapnik and Chervonenkis that the survey states as Theorem 3: uniform convergence is also necessary for consistency, which is why the finite VC dimension is not merely sufficient but exactly the condition.

## Evidence and limits

The VC dimension is a property of the class and not of the distribution, and the survey says what that costs: the capacity concepts "do not take into account particular properties of the distribution at hand", so they "often lead to rather loose bounds" ([[vonluxburg2008statistical]], Section 5.6). The bound is a guarantee that holds for every distribution, and for any one distribution it can be much weaker than what is true.

The dimension also says nothing about the algorithm beyond the fact that its output lies in the class. The bound covers every function in the class, so it covers the output of empirical risk minimization, of a regularized method, or of any other rule that returns a function of the class; the survey notes that this is both a strength and a weakness, since a bound that used more information about the function could be sharper ([[vonluxburg2008statistical]], Section 5.5).

For the networks this wiki studies, the VC dimension is a separate and much larger subject, which the page [[VC dimension of neural networks]] is planned to cover. The classical bound is the reference point against which the [[Generalization puzzle]] is stated: the networks that fit random labels have classes rich enough that the bound is vacuous, which is the subject of [[Uniform convergence]]. The VC dimension is not a claim that those networks generalize, and the finiteness of the dimension is not what explains their generalization.

## Where it is used

- [[Hypothesis class of VC dimension v]] is the condition on the function class under which [[Empirical risk minimization over a class of bounded VC dimension has bounded conditional mutual information]] bounds the information that the output carries about the sample.
- [[Uniform convergence]] uses the VC dimension as the classical capacity measure and sets out why the bound is vacuous for the networks that fit random labels.
- [[Generalization puzzle]] is the question that the classical bound leaves open: networks fit random labels perfectly, so capacity alone does not explain why they generalize on real labels.
- [[Memorization capacity]] is the finite-sample counterpart: how many arbitrary input-label pairs a model of a given size can fit exactly, the same question that the VC dimension asks of a class of binary functions, with the maximum taken over the choice of the inputs.
- [[Rademacher complexity]] is the data-dependent capacity measure that replaces the VC dimension when the distribution matters, planned on the hub [[Generalization]].
- [[VC dimension of neural networks]] is the planned page for the dimension of the classes that networks compute, which is the setting in which the classical bound is applied to deep learning.
