---
type: concept
summary: "The classes of Boolean circuits that bound what transformers compute."
home: "[[Expressivity]]"
prerequisites: ["[[Circuit complexity]]", "[[Transformers]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A transformer computes in a circuit whose depth is fixed by its number of layers, and the circuit class that contains it is set by its attention and its precision: unique hard attention stays inside AC0, averaging attention over floats inside TC0, and logarithmic precision with any attention inside uniform TC0.

**Circuit complexity of transformers** is the part of the theory of [[Expressivity of transformers]] that measures a transformer by the [[Boolean circuit|Boolean circuits]] that simulate one forward pass. A transformer has a fixed number of layers, and each layer applies a fixed sequence of operations to every position, so the forward pass is a computation of bounded depth: the question is which constant-depth circuit class contains it, and what that class can and cannot compute. The classes are the ones defined on [[Circuit complexity]]: [[AC0]] for constant-depth polynomial-size circuits with unbounded fan-in AND and OR gates, and [[TC0]] when threshold gates are added. The answer depends on two choices in the model. The first is attention: a head that selects one position, as in unique hard attention, can be simulated by a circuit that compares scores and selects a value, while a head that averages over several positions computes a sum, which a threshold gate can decide. The second is precision: when every value carries a number of bits logarithmic in the input length, any function of a constant number of values is a small circuit and the sum of the values is a threshold, whatever the attention does. The results below make this precise for three models ([[hao2022formal]]; [[merrill2022saturated]]; [[merrill2023parallelism]]), and all of them are about what the architecture can compute with some weights, not about what training finds.

## Intuition

A transformer layer is a fixed sequence of operations: it scores pairs of positions, normalizes the scores, mixes the values and applies a position-wise network. Circuit complexity reads this sequence as a circuit. The scores and the position-wise network are functions of a constant number of values of logarithmic size, and any such function is computed by a constant-depth circuit of polynomial size ([[hao2022formal]], Corollary 1); the only operation whose cost is not constant is the mixing over the input length. What the mixing can do is therefore what separates the classes.

Unique hard attention makes the mixing a selection. Each position attends to exactly one other position, the one with the largest score, and the output at that position is a copy of the attended value. A circuit can compare the scores, mark the maximum and select the corresponding value with a constant number of layers, so one transformer layer becomes a constant-depth circuit, and a fixed number of layers becomes a constant-depth circuit family. This is the route of [[hao2022formal]], and it is why the languages of unique hard attention transformers lie in [[AC0]].

Averaging changes the picture. A head that averages over a set of positions computes a sum of values divided by the size of the set, and a threshold gate decides whether at least a given number of its inputs are one. A circuit with threshold gates can therefore compute the averages of a saturated transformer over floats, and this is the route of [[merrill2022saturated]] to [[TC0]]. The gap between the two classes is not a technicality: Parity is outside [[AC0]], and a uniform attention head recognizes Majority ([[merrill2022saturated]], Theorem 3), which is outside [[AC0]] as well ([[hao2022formal]], Corollary 2). Averaging buys counting, and counting is what a threshold gate does.

Precision enters on top of attention. If every value is held to a number of bits logarithmic in the input length, then every function of a constant number of values is computed by a constant-depth circuit of polynomial size, and the sum of polynomially many values is computed by a threshold circuit. The construction can be made uniform when the internal functions are computable in logarithmic space, which is the condition of [[merrill2023parallelism]] and the reason its bound is uniform [[TC0]] rather than the non-uniform class. The three bounds are therefore a ladder in what the model is allowed: unique hard attention is confined to the weakest class, averaging moves the bound up, and logarithmic precision with any attention gives the uniform version of the top bound.

## The smallest model that shows it

A single attention head already shows the whole range. With unique hard attention the head copies the value of the position with the largest score, and the rest of the layer is a function of that one value; a circuit that compares the scores and selects the value simulates the head in constant depth. With uniform attention the same head averages all values, and on a string of bits it computes the fraction of ones. Thresholding that fraction at one half decides Majority, which is not in [[AC0]] (the separation of Furst et al., recorded in [[hao2022formal]], Section 7). One uniform head therefore already leaves [[AC0]], while one unique hard-attention head stays inside it.

The same one-head picture shows why the datatype matters. Over the rationals, a saturated transformer can encode the whole input in the denominator of a sum of prime reciprocals and use an arbitrary activation block as an oracle, so it recognizes every formal language; over floats, the values stay within a logarithmic number of bits and the whole model is simulated by a threshold circuit ([[merrill2022saturated]], Theorems 1 and 5). The architecture is the same in the two cases, and the datatype is what changes the answer.

## Formal statement

The first bound is for the weakest attention: Hao et al. show that a transformer whose heads select one position each, with arbitrary internal functions, recognizes only languages in [[AC0]] ([[hao2022formal]]).

![[Unique hard-attention transformers recognize only languages in AC0]]

The separation that gives the first bound its content is classical: Parity is outside [[AC0]] ([[merrill2022saturated]], Section 4), so a model confined to [[AC0]] cannot recognize it. A uniform attention head, by contrast, recognizes Majority ([[merrill2022saturated]], Theorem 3), which is also outside [[AC0]] (the separation of Furst et al., recorded in [[hao2022formal]], Section 7).

![[Parity is not in AC0]]

The second bound allows attention to average over a chosen subset of positions. Merrill et al. show that over floats the model is simulated by a non-uniform threshold circuit, while over the rationals it is universal ([[merrill2022saturated]]).

![[Saturated transformers over the rationals are universal and over floats lie in TC0]]

The third bound drops the restriction on attention and keeps only a bound on precision: Merrill and Sabharwal show that a transformer whose values carry a logarithmic number of bits, and whose internal functions run in logarithmic space, is simulated by a uniform threshold circuit ([[merrill2023parallelism]]).

![[Log-precision transformers recognize only languages in uniform TC0]]

The upper bounds have a lower-bound counterpart in the setting where the circuit is given as part of the input: a transformer can evaluate any threshold circuit that it is given ([[merrill2023parallelism]]).

![[A transformer evaluates any threshold circuit given as input]]

## Evidence and limits

The three bounds are for different models, and the differences are the choices of attention, datatype and precision. The first holds for unique hard attention: with arbitrary internal functions in the generalized model, and with rational values and ReLU networks in the restricted one. It does not cover averaging: the source cites prior results that averaging hard attention recognizes Majority (Pérez et al., 2019) and Dyck-1 (Bhattamishra et al., 2020), and both are outside [[AC0]] ([[hao2022formal]], Section 7 and Corollary 3). The second covers averaging over floats and is non-uniform, and it does not cover softmax attention, because the exponential is not size-preserving and the proof needs every value to stay within a logarithmic number of bits ([[merrill2022saturated]], after Corollary 4.1). The third covers any attention, including softmax, and is uniform, but it assumes logarithmic precision and logarithmic-space internal functions ([[merrill2023parallelism]], Section 4).

None of the bounds settles the exact class of a trained transformer. Each is an upper bound on a family of circuits, one for each input length; the consequences for solving hard problems are asymptotic in the length, as [[merrill2023parallelism]] says. The second and third are also about a model with a scalar readout that accepts or rejects a string, not about a decoder that generates text; [[merrill2023parallelism]] says its results extend to multi-class classification and to next-token prediction, but a decoder that conditions on its own output is outside its setup.

The upper bounds are not known to be tight. The statement above on evaluating a threshold circuit shows that a transformer can solve the circuit value problem for a threshold circuit given as part of its input, which [[merrill2023parallelism]] uses to define advice transformers, and [[merrill2022saturated]] shows that saturated transformers over the rationals are universal. The source of the uniform bound says that whether it is tight is open (Section 7). Whether [[TC0]] contains all regular languages is also open, which is why the float bound does not settle which regular languages a saturated transformer recognizes ([[merrill2022saturated]], Section 4).

The bounds are about representability, not learning. Each source states its result for a transformer with given weights, and none of them analyses a training procedure ([[hao2022formal]]; [[merrill2022saturated]]; [[merrill2023parallelism]]). The gap between what the architecture can represent and what a trained model does is the subject of [[Generalization]], not of this page.

## Relation to other ideas

Circuit complexity is one of several ways to state the limits of a transformer, and it is the one that speaks about a single forward pass. [[Chain-of-thought expressivity]] measures what additional passes buy, [[Computational power of recurrent networks]] states its results for recurrent architectures, and [[Turing completeness of transformers]] asks when a transformer can simulate any computation.

The classes themselves are defined and compared on [[Circuit complexity]], which also records the separation of [[AC0]] from [[TC0]] and the fact that Parity is outside the former. [[Expressivity of transformers]] places these bounds beside the positive results: universal approximation for sequence-to-sequence maps, the constructions that implement gradient descent in context, and the limitations of hard and soft attention on Parity and Dyck ([[hahn2020theoretical]]). This page is the circuit-complexity part of that picture, and it is the part that turns a statement about attention into a statement about a standard complexity class.

The word *circuit* has a second meaning in this wiki. [[Circuits and mechanistic interpretability]] uses it for a subgraph of the computation graph of a trained network, selected to explain one behaviour; that is not a Boolean circuit, and the two pages are about different objects. The circuit classes here are a model of what the architecture can compute, not a description of what a particular trained model has learned.
