---
type: model
aliases: [Single-layer perceptron]
summary: "A single threshold unit: one of the oldest models of learning, whose convergence on separable data and whose limits are known exactly."
home: "[[Model systems]]"
prerequisites: ["[[Linear predictor]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A perceptron is one threshold unit — a linear predictor with a sign — so the inputs it calls positive and the inputs it calls negative are the two sides of a hyperplane; on separable data the perceptron algorithm makes a finite number of mistakes bounded by the squared size of the inputs over the squared margin, and without a separator its guarantee is only relative to the loss of a competitor.

The **perceptron** is a linear classifier that predicts with the sign of the inner product of the input and a weight vector ([[orabona2019online]], Section 8), proposed by Rosenblatt (1958) (Section 8.3). It matters because it is a model small enough that the two questions of learning theory can be answered exactly — which labellings a model can represent, and whether a learning rule finds one — and because both answers are geometric: a hyperplane, a margin, and a count of mistakes. The model sits under the [[Multilayer perceptron]], whose units are linear maps followed by an activation and whose one-unit, thresholded case it is, and under the [[Teacher-student setup]], where a perceptron is the student whose generalisation error is computed in a high-dimensional limit.

No interactive figure of this wiki plots the perceptron, so the page shows none.

## Definition

![[Perceptron (definition)]]

The definition fixes the model as a [[linear predictor]] followed by a threshold. The output is the sign of an inner product, so the set of inputs the unit calls positive is a half-space whose boundary passes through the origin; the two classes are the two sides of that hyperplane. A bias is not part of the definition: it is recovered by appending a coordinate equal to one to every input, which moves the boundary off the origin.

The unit is linear in the input and linear in its weights. That is what makes the model analysable and also what limits it: everything it can represent is decided by one hyperplane, and nothing it computes depends on the input except through one weighted sum.

## The learning rule

![[Perceptron algorithm (definition)]]

The rule is mistake-driven. It leaves the weight vector alone when the prediction is right and, when the prediction is wrong, adds the input multiplied by its label. The final weight vector is therefore a sum of the misclassified inputs, each with its label, and lies in the span of the data. There is no learning rate to choose, because scaling the update leaves every prediction and every mistake unchanged.

The rule is not gradient descent on the loss it is compared against, and the source is explicit that it is not online subgradient descent on the hinge losses of its competitors: it is compared with a competitor's cumulative loss, but it does not minimize one ([[orabona2019online]], Section 8.2).

## Why theory uses it

- **It is a model small enough that representation and learnability are both settled.** The definition fixes the function class, and the convergence theorem below bounds how many mistakes a rule makes before it finds a separator. Both answers are exact, not asymptotic.
- **The analysis is geometry.** The bound is a function of two numbers, the largest norm of an input and the margin of the separating vector. A reader can draw the two and see why a small margin costs mistakes, and no approximation theory is needed.
- **It is where the capacity question starts.** How many random patterns one unit can store, and how that number grows with the input dimension, is the subject of [[Storage capacity of the perceptron]]; this page does not restate it.

## What it reproduces

**The algorithm converges on separable data, and the margin sets the rate.** What is proved exactly about learning in this model is that a mistake-driven rule stops making mistakes when a separator exists:

![[Perceptron convergence theorem]]

The bound is $r^2 \lVert u \rVert^2$: the squared radius of the data divided by the squared margin of the smallest separating vector. It holds for every number of rounds and every input dimension, so the number of mistakes does not grow with the length of the sequence; what it grows with is how close to the data the separating hyperplane has to pass. The source derives it by writing the perceptron as online subgradient descent with a fixed step size on the linear losses built from the misclassified inputs, and the step size cancels because only signs matter ([[orabona2019online]], Section 8.2).

**A perceptron student is solved exactly against a teacher.** The same unit appears in the [[Teacher-student setup]], where the labels come from a fixed teacher and the error is measured against it. There the perceptron is fitted by empirical risk minimisation rather than by the mistake-driven rule, and in the limit where the sample and the dimension grow together its generalisation error reduces to a few overlaps:

![[The generalisation error of the teacher-student perceptron depends only on the overlaps]]

That result is about a multi-class perceptron, the single-layer model with one weight vector per class, and it is a statement about the limit in which the sample and the input dimension grow in proportion. It says that the error of the fitted student is a function of the teacher-student overlap, the student self-overlap and the teacher self-overlap, not of the individual weights.

**Capacity is a separate subject.** How many random dichotomies a single unit can realize is treated on [[Storage capacity of the perceptron]]; this page records the question and does not answer it.

## What it leaves out

**Labellings that no hyperplane separates.** The definition fixes the decision boundary: for every $w$, the inputs the unit calls positive and the inputs it calls negative lie in the two open half-spaces bounded by $w^\top x = 0$. A labelling that no hyperplane separates is therefore not one the model computes. The XOR labelling is the standard example:

![[No linear classifier separates the XOR data]]

The limitation is in the model and not in the algorithm: no choice of $w$ or of the update removes it.

- **Data without a margin.** The convergence theorem assumes a positive margin. The source's general bound compares the number of mistakes with the cumulative hinge loss of a competitor and grows with that loss, so without a separator it does not bound the mistakes by a constant; the guarantee is relative to the best competitor rather than absolute.
- **Depth and features.** The unit is linear in the input. It has no hidden layer, so it cannot construct a feature that is not already a coordinate, and a target that depends on a nonlinear combination of the inputs is outside it unless that combination is supplied as an input. The [[Multilayer perceptron]] is the model that adds the hidden layers.
- **A bias and a scale.** The definition has no bias term, and the algorithm's update has no scale: the bias is supplied from outside by an appended coordinate, and the scale is irrelevant because it does not change the predictions.
- **Statistics.** The chapter this page rests on is worst-case and online. It gives no generalisation bound in terms of a data distribution and no capacity calculation; the distributional statement on this page is the teacher-student result, which is asymptotic and for a different fitting rule.

## Relation to other ideas

- [[Linear predictor]] — the perceptron is a linear predictor with a threshold; the definition of the predictor fixes the inner product, and the perceptron fixes the sign.
- [[Maximum-margin classifier]] — the smallest vector $u$ of the convergence bound is the maximum-margin classifier scaled to margin one, so the bound is the squared radius of the data over the squared margin.
- [[Multilayer perceptron]] — the architecture of stacked linear layers with a pointwise activation between them; the perceptron is its one-unit case with a threshold output, and the alias *perceptron* is not used for the network.
- [[Teacher-student setup]] — the model system in which the perceptron is the student and its generalisation error is computed.
- [[Grokking in a solvable perceptron model is a phase transition]] — a perceptron trained by gradient flow with penalties on separable data, where the test error falls to zero in a transition rather than at a finite mistake count; it is a different training rule from the one on this page.
- [[Storage capacity of the perceptron]] — the planned page on how many random patterns a single unit can store.
