---
type: model
aliases: [Modular arithmetic task, Modular tasks, Arithmetic modulo a prime]
summary: A complete table of a binary operation on the residues modulo a modulus, with a fraction of its pairs held out, studied as an exact testbed for learning an algorithm.
home: "[[Model systems]]"
prerequisites: ["[[Multilayer perceptron]]", "[[Squared loss]]"]
frameworks: []
explains: ["[[Grokking]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
review: draft
---

> [!claim]
> A modular arithmetic task is the complete table of a binary operation on the residues modulo a modulus, with a fraction of its pairs held out; the target is known exactly, the table is small enough to enumerate, and what a network learns in it can be read as an algorithm.

**Modular arithmetic tasks** are the family of classification problems in which the input is a pair of residues modulo a modulus $P$ and the target is the result of a binary operation on them: a sum, a product, a difference, a quotient or a composite expression. The symbols carry no structure of their own, so the network sees only the equations, and the whole target function is a table of $P^2$ entries, of which a fraction is used for training. The family is a model system in the sense of this wiki: everything about the task is finite and known in advance, and the only unknown is what the trained network does.

The setting matters for two reasons. It is where grokking was first observed, on small transformers trained on binary operation tables ([[power2022grokking]]), and it is a setting in which the solution a network finds can be written down and compared with the one it reaches ([[nanda2023progress]]; [[gromov2023grokking]]). This page defines the task, says why theory uses it, and separates what the literature computes about it from what it only observes.

## Definition

![[Modular arithmetic task (definition)]]

The case studied most often in the work below is addition, which this wiki defines separately as the [[Modular addition task]]. The definition above fixes the data and the target; the architecture, the loss and the optimizer are separate conditions. Two presentations of the same task are in use. In the one above each residue is a one-hot vector, which is the form that [[gromov2023grokking]] analyses. In the other the two operands are separate tokens in a sequence and the output is read at a special token, which is the form that [[nanda2023progress]] trains; [[power2022grokking]] tokenizes the equation with the result as a separate token. The operation can be addition, subtraction, multiplication, division, a polynomial or the composition of permutations, and the difficulty depends on it.

## Why theory uses it

- **The target is exact and finite.** There is no label noise and no distribution to estimate: the target of every one of the $P^2$ pairs is determined by the operation, so the test set is the complement of the training set and a test error is a count of table entries that the network gets wrong, not a sample average. [[power2022grokking]] introduce these tables as a setting in which data efficiency, memorization and generalization can be studied in detail.
- **The symbols are given no structure.** Each residue is a separate symbol with no internal relation to the others, so any structure the network uses has to be learned from the equations themselves rather than given by the input representation ([[power2022grokking]], Section 1).
- **What the network learns can be read.** The target is a sum, a product or a composition, an operation whose structure is known, so a solution can be described as an algorithm and checked against the network's weights. [[nanda2023progress]] reverse-engineers a one-layer transformer into a Fourier multiplication algorithm, and [[gromov2023grokking]] writes down a closed-form set of weights that solves a class of the tasks exactly in the infinite-width limit.
- **The difficulty is controlled by the operation.** Some operations are symmetric in their two arguments, and [[power2022grokking]] reports that they tend to need less data for generalization than their non-symmetric counterparts; other operations did not generalize within the paper's optimization budget at any fraction up to 95%. In the experiments of [[power2022grokking]] the operation varies while the architecture and the data format are held fixed.
- **It is small.** The whole dataset is $P^2$ equations, and the experiments fit on one GPU and are repeated over several seeds ([[power2022grokking]]).

## What it reproduces

### Grokking

In this family a network can first fit the training pairs and then, long after, improve on the held-out pairs. In the two-layer quadratic network with no explicit regularization, this happens for many operations under plain full-batch gradient descent, and regularization or an adaptive optimizer changes when it happens and at which fraction but is not needed for it.

![[Grokking on modular arithmetic without explicit regularization]]

The same pattern is what [[power2022grokking]] first reported for small transformers on binary operation tables ([[Grokking of transformers on binary operation tasks]]), and what [[nanda2023progress]] analyses in a one-layer transformer on addition modulo a prime ([[Grokking proceeds through memorisation, circuit formation and cleanup]]). The explanations that have been proposed for it are collected on the page [[Grokking]].

### A closed-form solution

For addition and for a class of related operations, the weights that solve the task can be written down. They are cosines at the frequencies $2\pi k/P$, with phases that make the terms of different units interfere constructively at the target residue. The construction is exact only in the limit of infinite width, which is a condition of the result below.

![[Analytic weights solve modular addition in a two-layer quadratic network]]

The same construction covers every operation of the form $u(r)+v(s) \bmod P$, and, when $F$ is invertible, every operation of the form $F(u(r)+v(s)) \bmod P$; only the first layer changes with the operation, and the readout changes when $F$ does.

![[Analytic weights solve modular tasks built from two single-variable functions]]

For a class of operations, then, there is a set of weights that solves the task, and the paper reports that the optimizer finds weights close to them. In a trained one-layer transformer, [[nanda2023progress]] reverse-engineers a Fourier multiplication algorithm that uses discrete Fourier transforms and trigonometric identities ([[Fourier multiplication algorithm for modular addition]]).

### Which operations are learned

Grokking is not a property of the family as a whole: it depends on the operation, and the paper reports a cubic operation that does not generalize at a training fraction of 0.9 and above.

![[A cubic modular task is not grokked by a two-layer quadratic network]]

For the operations that are learned, the paper reports a mixed picture. Operations of the separable form above have a closed-form solution that the optimizer approximately finds. Operations that are the product of a function of each operand can also be grokked, but [[gromov2023grokking]] says it has no analytic solution for them. Sums of two such terms need more data and more epochs, and the cubic example above is not learned at a training fraction of 0.9 and above. The paper says it is not clear how to predict, from the operation and the architecture, which of these will happen (Section 3.2).

## What it leaves out

- **Generalization is in-distribution only.** The held-out pairs come from the same $P^2$ table, so the test asks only whether the network fills in the missing entries of a known finite table. It does not ask whether the learned algorithm extends to a larger modulus, to longer expressions or to a different operation, and none of the analytic results is a statement about that.
- **There is no natural geometry.** The residues are unrelated symbols or one-hot vectors, so the task has no notion of two inputs being close, and the features that the solution uses are Fourier modes of the cyclic group, which come from the group structure and not from a metric on the inputs. What is learned here need not be what a network learns on images or text.
- **The modulus is small.** The whole table is enumerated, and $P$ is a few hundred at most in the experiments. [[gromov2023grokking]] reports that the critical training fraction decreases as the modulus grows, but gives no derivation of the dependence.
- **The analytic solution is not a statement about training.** It exhibits weights that solve the task and improve with width. It does not show that gradient descent reaches them, and the source's evidence that it does is a comparison of the learned weights with the construction in figures.
- **The operations that are learned are not classified.** The closed form covers one class of operations, and the paper says that a criterion for which operations grok is not known. The page can say which cases were tried and which were not, and no more.
- **The architecture is shallow.** The closed-form solution is derived for a single hidden layer with a quadratic activation, and the paper says its solutions work only for a single-hidden-layer network (Section 5.2). The transformer results are for one- and two-layer models. Nothing here is a statement about deep networks.
