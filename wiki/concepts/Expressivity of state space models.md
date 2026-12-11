---
type: concept
summary: "What linear recurrences and state space models can and cannot compute, compared with attention."
home: "[[Expressivity]]"
prerequisites: ["[[Expressivity of transformers]]", "[[Computational power of recurrent networks]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A state space model is a linear recurrence with a fixed-size state, and its power is bounded: the common variants lie in constant-depth threshold circuits, a nonnegative gate at finite precision limits them to the star-free regular languages, and a state of a given size cannot copy a longer string — so they do not track state better than transformers, although they model some state-tracking tasks that transformers learn poorly.

**Expressivity of state space models** is the study of what a state space model can compute with the best choice of its weights, and of how that compares with attention. A state space model reads a sequence one token at a time and carries a state vector, as a recurrent network does, but its update is linear in the state, which lets it be computed as a convolution during training ([[sarrof2024expressive]], Section 2.1; [[merrill2024illusion]], Section 2.1). S4, Mamba and their relatives are built from such layers, and they are attractive because inference needs a memory that does not grow with the context. The question is what that fixed memory costs. Three lines of work answer it: circuit complexity places the common variants in the same class as transformers ([[merrill2024illusion]]), formal language theory characterizes exactly which regular languages they model ([[sarrof2024expressive]]), and a counting argument bounds the strings they can copy ([[jelassi2024repeat]]). None of these results is about what training finds; they are about what the architecture can represent.

## Intuition

Unroll the recurrence of a [[state space model layer]]. With a gate $a_t$ and an increment $u_t$ computed from the input, the state after $t$ steps is

$$h_t = \Bigl(\prod_{i=1}^{t} a_i\Bigr) h_0 + \sum_{j=1}^{t} \Bigl(\prod_{i=j+1}^{t} a_i\Bigr) u_j ,$$

where the products are entrywise. The state is therefore a weighted sum of the increments, with weights that are products of gates: a gate near one carries an old increment forward, a gate near zero forgets it. Two things follow, and the papers turn each into a theorem.

First, when the gate and the increment do not depend on the input, the weight of an increment depends only on the distance to the present, and the whole layer is a convolution with a fixed kernel. A product of fixed matrices is a matrix power, and matrix powering is a very parallel operation; this is why the layer lands in constant-depth threshold circuits ([[merrill2024illusion]], Section 4). Second, when the gate is nonnegative, the products cannot change sign, which rules out the sign-flipping construction of Parity; the source proves that on a run of ones the state converges, so it cannot encode the parity of the length ([[sarrof2024expressive]], Section 3.2). Attention is different in both respects: it keeps every token, so a head can read an arbitrary position, and it is not a recurrence at all. The comparison is not one of raw power — both architectures sit in the same circuit class ([[merrill2024illusion]], Section 2.3) — but of which tasks are easy and which are impossible.

## The smallest model that shows it

Take one state dimension, a scalar gate and a scalar increment, and suppose the input is a string of zeros and ones. The recurrence is $h_t = a_t h_{t-1} + u_t$. For Parity, the source sets the initial state to one, the increment to zero, the gate to minus one on a one and to one otherwise: then the sign of the state after $t$ symbols is the parity of their number of ones ([[sarrof2024expressive]], Section 3.2 and Figure 2). The construction needs a negative gate, and it needs the gate to depend on the input; with a nonnegative gate the sign can never change, and the state on a run of ones converges to a limit that cannot encode the parity of the length. This is the smallest instance of the formal result below, and it also shows why the negative gate is the design choice that the theorem turns on.

For the copy task, take any model whose state is a vector of finitely many bits. To copy a string, the model must reach a different state after each string, because the tokens it emits next are a function of the state alone. There are $D$ to the power $T$ strings of length $T$ over a dictionary of size $D$, and only finitely many states, so once the length exceeds the logarithm of the number of states, most strings cannot be copied ([[jelassi2024repeat]], Section 2.3). A transformer does not have this problem, because its attention reads the tokens themselves: a depth-two construction copies strings of length exponential in its number of heads ([[jelassi2024repeat]], Theorem 2.3).

## Formal statement

The results fall into three groups: where the common variants sit in the circuit hierarchy, which languages they recognize, and how much they can copy.

**The circuit bound.** The first two theorems are the containment on which the state-tracking consequences rest ([[merrill2024illusion]], Theorems 4.2 and 4.4). Both are for a model of bounded depth, with values of logarithmic precision, and both are about the convolutional form of the layer.

![[A non-gated state space model is computable in constant-depth threshold circuits]]

The second theorem allows the gate to depend on the input, as Mamba's does, provided it stays diagonal ([[merrill2024illusion]], Theorem 4.4).

![[A diagonal state space model is computable in constant-depth threshold circuits]]

The consequence is that state tracking of the kind that needs a recurrent state is out of reach ([[merrill2024illusion]], Corollary 4.7). The word problem for the symmetric group on five elements is the canonical example: it asks for the product of a sequence of permutations, and it is complete for logarithmic-depth circuits, so it is outside the class unless the two classes coincide.

![[No state space model with the S4 or S6 architecture solves the word problem for S5]]

**Which languages.** The circuit bound is coarse: it says what the models cannot do, not which tasks they can. Formal language theory gives a sharper answer for the regular languages. The first result is negative and identifies the design choice that causes it: a gate that cannot be negative cannot count modulo two ([[sarrof2024expressive]], Theorem 3.2).

![[A state space model with a nonnegative gate cannot recognize Parity]]

The second is the exact characterization. It says that the same condition that rules out Parity leaves exactly the star-free languages, and no others among the regular ones ([[sarrof2024expressive]], Theorem 3.4).

![[A state space model with a nonnegative gate models exactly the star-free regular languages]]

The characterization has a positive side that the circuit bound hides: state space models are good at some state tracking that transformers find hard ([[sarrof2024expressive]], Section 3.3). The Flip Flop language is the example, and two layers suffice at finite precision (Theorem 3.1).

![[A two-layer state space model tracks Flip Flop at all lengths]]

**How much they can copy.** The last group is about memory rather than about circuits or languages. The theorem bounds the error of any model with a fixed-size state on the copy task, and the experiment measures the gap on trained models.

![[A state space model cannot copy inputs longer than its state]]

![[Transformers learn to copy and generalize better than state space models]]

## Evidence and limits

The formal results are proved, but each has a condition that matters. The containment in constant-depth threshold circuits is proved outright ([[merrill2024illusion]], Theorems 4.2 and 4.4); the separation it yields is conditional on the two circuit classes differing, which nobody has proved. The containment holds at every depth that does not grow with the input, so a model whose depth grows with the length is not covered, and it is about the convolutional form, which over floating point is not guaranteed to compute the same function as the recurrent form ([[merrill2024illusion]], Section 2.1). The language characterization is for finite precision and a nonnegative gate; a model with complex-valued coefficients that is neither nonnegative nor time-invariant can represent all regular languages known to be in [[TC0]] ([[sarrof2024expressive]], Theorem B.22), and a gate that may be negative recognizes Parity (Section 3.2 and Figure 2). The copy bound is about the input-dependent memory alone: it leaves the number of parameters and the run time of the update unconstrained, and so holds for any model with a fixed-size state, however many parameters it has ([[jelassi2024repeat]], Remark 2.1).

The experiments agree with the theory but do not replace it. S4, Mamba and transformers need a depth that grows with the sequence length on the word problem of the alternating group on five elements, while a one-layer RNN and an input-dependent state space model solve arbitrarily long sequences ([[merrill2024illusion]], Section 6). Mamba learns all star-free languages in a suite of 27 with strong length generalization and performs poorly on the non-star-free ones, as the characterization predicts ([[sarrof2024expressive]], Section 4). Transformers learn the copy task with about 100 times fewer samples than the best state space models and generalize to strings 20 times longer than those they were trained on ([[jelassi2024repeat]], Sections 3.2 and 3.3). Each of these is a measurement on the architectures and sizes that were tried; the paper says its theory bounds what the model can represent, while the experiments test what is learned ([[jelassi2024repeat]], Section 1).

What the theory does not say is equally important. The negative results are about the common linear variants; a minimal change escapes them. Making the transition matrix depend on the input, as Liquid S4 does, gives a one-layer model that recognizes every regular language once a beginning-of-string symbol is prepended, including the word problem ([[merrill2024illusion]], Theorem 5.2); adding a nonlinearity to the recurrence recognizes every regular language without that symbol (Theorem 5.1). The source says it is an open question whether such models are practical at the scale of language models (Section 5.3). Nor do the results say that a trained state space model fails on the lengths it was trained on: they are asymptotic, and a model of bounded length can do what the theorems rule out in the limit.

## Relation to other ideas

The comparison with attention is the point of the page. Both architectures lie in constant-depth threshold circuits when their depth is fixed and their precision is logarithmic, so neither is more powerful in the coarse sense; what separates them is the tasks that are easy. State space models with a nonnegative gate at finite precision model the star-free regular languages at every length, which transformers can represent but, in the constructions the source cites, not in a length-generalizing way ([[sarrof2024expressive]], Section 3.3). Transformers can copy an input of exponential length with a depth-two construction, which a fixed-size state cannot ([[jelassi2024repeat]], Theorems 2.3 and 2.7). The two advantages are of different kinds: one is about state tracking with a small memory, the other about access to the whole context.

This places the page beside [[Expressivity of transformers]], which is about what a fixed-depth transformer can compute, and beside [[Computational power of recurrent networks]], which is about the automata that recurrent networks simulate. A state space model is a recurrent network with a linear update, and the construction in the source that recognizes every regular language applies a nonlinearity at each recurrent update ([[merrill2024illusion]], Section 5.1); the linearity is what lets the layer be computed as a convolution. The empirical side connects to [[length generalization]]: state space models do well on the star-free languages, learn the counter languages but generalize on them less well than transformers, and fail on those that require modular counting or storing the whole context ([[sarrof2024expressive]], Section 4; [[jelassi2024repeat]], Sections 3.2 and 3.3). The question of which mixture of attention and state spaces is best is left open by these results; the source of the language characterization suggests hybrid architectures as one direction ([[sarrof2024expressive]], Section 5).
