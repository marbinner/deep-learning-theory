---
type: concept
summary: "Transformers that apply the same block repeatedly, and the algorithms they can express."
home: "[[Expressivity]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A looped transformer applies one block of layers again and again, so its depth is a number of loops rather than a number of distinct layers; the loops are what give it its power — a constant-depth looped transformer can run any program given as input, simulate chain of thought, and length-generalize on tasks whose solution is a loop — and its cost — tying the weights across depth buys parameter efficiency at the price of the flexibility that distinct layers carry.

**Looped transformers** are transformers whose layers are one block of weights applied repeatedly, the same computation run once per loop, rather than a stack of distinct layers. The idea sits at the crossroads of three questions this wiki treats separately. It is an answer to the [[Expressivity of transformers|expressivity]] of depth: a transformer of constant depth computes a bounded-depth circuit of its input, so to run a computation of unbounded depth the depth must come from somewhere, and looping moves it from the number of layers to the number of applications of one layer. It is a form of [[Recurrent networks|recurrence]]: the state that the loop carries is the hidden state of the previous application, and the architecture is a transformer run as a recurrent network. And it is a form of weight tying: the same weights serve every loop, which is what makes the model small in parameters, and the weight-tying representation result recorded in [[Deep equilibrium models]] shows that tying does not by itself restrict what a network of a given depth can represent. The three questions the page collects answers are what a looped transformer can compute when its weights are chosen well, what training finds when the loops are learned, and where the evidence stops.

## Intuition

A transformer block is a function: it takes the current state of the sequence and returns a new one. A looped transformer applies that function again and again to its own output, injecting the original input at each application. What the architecture gains is that the computation is no longer bounded by the number of layers: the state after $T$ loops is the block applied $T$ times, and $T$ can be as large as the task needs. The computation that a stack of $L$ distinct layers performs in one pass, a looped transformer performs in $L$ passes of one block, and a program that needs more steps than any fixed depth can carry can be run by looping until it finishes.

The cost is the same coin seen from the other side. The block is the same at every loop, so the transformation of the state cannot change from loop to loop: whatever varies across depth must be carried in the state itself, and the weights cannot specialize per step. Two consequences follow, and the sources measure both. The first is parameter efficiency: a model whose blocks are tied has as many parameters as one block, so a recursive transformer built from a pretrained model keeps most of its capability with a fraction of the weights ([[bae2025]]). The second is that the loop must be steered from outside: the program a looped computer runs lives in its input, and the number of loops a task needs must be given or estimated, because the weights do not know when to stop.

## The smallest model that shows it

The smallest setting in which looping adds power is the one [[giannou2023]] build: an input sequence that holds a program, and a transformer of nine layers and two heads that, run recurrently, executes the program one instruction per loop. The program is written in SUBLEQ, the single instruction "subtract and branch", which is universal: any computer program translates into it. The transformer keeps the program counter, the memory registers and a scratchpad in the input sequence, and each loop fetches the instruction the program counter points to, applies it, and updates the counter. The depth of the transformer is nine and does not grow with the length of the program; the number of loops does, and that is where the computation time goes. The same construction, extended to instructions that call any of $M$ transformer-implemented functions, runs any program of a flexible instruction set (FLEQ) with a depth of nine plus the depth of the deepest function block ([[giannou2023]], Theorem 2).

The second smallest setting is the one the theory of [[saunshi2025]] gives: composing $N$ elements of a finite group, a task whose solution is a loop of pairwise products. A single transformer block of one layer, looped $\lceil \log_2 N \rceil$ times, computes the product, which matches the best known depth upper bound for non-looped transformers while using one shared block instead of a different attention matrix per layer. The number of loops is logarithmic in the number of elements, which is the shape a parallel reduction takes, and it is the smallest demonstration that a loop of constant depth does the work of a depth that grows with the input.

## Formal statement

The results are expressiveness results: they say what some parameters compute, not what training finds. The first two are constructions of explicit weights.

![[A nine-layer looped transformer runs SUBLEQ programs]]

![[A looped transformer runs any FLEQ program with depth that does not grow with the program]]

Both are statements of [[Turing-machine simulation]]: a constant-depth looped transformer, given the program in its input, runs any program of a universal instruction set, and the depth does not grow with the program. The third is the construction of [[saunshi2025]] for group composition.

![[A looped transformer composes n group elements in logarithmic depth]]

The fourth is the trained model. [[fan2025]] define the $n$-RASP-L class — tasks whose solution applies one [[RASP-L program]] a number of steps $T(n)$ that depends on the input length — give $n$-RASP-L solutions for parity, copy and addition, and train a looped transformer with input injection and step-dependent supervision on the final answer.

![[Looped training length-generalizes on algorithmic reasoning tasks]]

The last is the measurement at language-model scale.

![[A recursive transformer outperforms a reduced-size model of the same parameter count]]

[[xie2026expressivity]] adds the comparison that gives the page its second architecture: the same block looped with the context refreshed every loop, standard looping, against the same block looped with the keys and values frozen at the input, the [[Frozen-KV looped transformer|frozen-KV looped transformer]]. Standard looping keeps its power over depth: it simulates any unshared transformer of the same depth with wider states.

![[A looped transformer simulates any unshared transformer of the same depth with wider states]]

It also folds any number of parallel heads of a one-layer transformer into two single-head loops, strictly more than one layer computes, which is why the inclusion is strict.

![[Two single-head loops simulate any one-layer transformer with parallel heads]]

Freezing the cache turns looping into a communication protocol, and the protocol forces a cost the frozen architecture pays on tasks a standard loop solves in few loops: the frozen model needs $k$ loops for $k$-hop pointer chasing, linearly many loops for set disjointness, and a single parameter set that meets the $k$-loop bound in the frozen class while a standard loop needs only logarithmically many.

![[A frozen-KV looped transformer is a two-party communication protocol]]

![[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]]

![[A frozen-KV transformer computes pointer chasing in logarithmically many loops]]

![[Set disjointness needs linearly many loops when the key-value cache is frozen]]

## Evidence and limits

The evidence splits along the same line as the statements. The constructions of [[giannou2023]] and [[saunshi2025]] are proofs with explicit weights: nothing is proved about whether gradient descent finds them, [[giannou2023]] hardcode the weights of their constructions (Section 1) and list experimental validation as an open problem (Section 10), and [[saunshi2025]] prove its theorems for explicit constructions. The constructions also assume a fixed precision — [[giannou2023]] store each integer of the emulated computer in a fixed number $N$ of bits and [[saunshi2025]] run on fixed-point numbers of a constant precision, the condition [[Constant-precision state]] records — and that the loop runs for as many steps as the program needs, which is the condition [[Unbounded computation time]].

The trained results are measurements on synthetic tasks and on pretrained language models. [[fan2025]] report that a looped transformer trained up to 20 digits generalizes to near-perfect parity at 40 digits, where next-token prediction trained to a matched effective depth fails; the tasks are the $n$-RASP-L tasks of the source's own design, the training needs the ground-truth number of steps for each example, and the source's limitations section says the class does not support tasks that need several loops followed by each other. [[bae2025]] report that a recursive Gemma 1B built by looping one block beats a reduced-size model of the same parameter count by up to 13.5 points of few-shot accuracy, and that a relaxed variant with rank-512 low-rank modules matches full Gemma 2B; these are experiments on three model families uptrained on one corpus, with no theorem, and the source says scaling to 7B and beyond is future work. [[saunshi2025]] report at 1B scale on 250B tokens of the Pile that looped models have worse perplexity than the iso-flop non-looped baseline but a smaller gap on reasoning tasks, with accuracy scaling logarithmically with the effective depth; the paper itself says "reasoning" is not well-defined. None of the trained results is a guarantee: they say what these models did on these tasks, not what a looped transformer must learn.

The page shows no figure: no figure of this wiki plots a looped transformer, and the statements above are either constructions or measurements on tasks no figure here reproduces.

## Relation to other ideas

- [[Expressivity of transformers]] is the parent question: what a transformer of fixed depth can compute. Looping moves the depth budget from the number of layers to the number of applications of one layer, which is why the constant-depth bounds there do not apply to a looped transformer run for many steps.
- [[Chain-of-thought expressivity]] is the decoding-time sibling: intermediate tokens let a fixed-depth transformer simulate recurrence by feeding its output back as input. A looped transformer does the same with its hidden state instead of with tokens, and [[saunshi2025]] prove that a looped transformer with $L + O(1)$ layers simulates $L$ steps of chain of thought of a non-looped transformer (Theorem 5.4).
- [[Deep equilibrium models]] are the fixed-point limit of the same idea: where a looped transformer runs a fixed or given number of loops, a deep equilibrium model solves for the limit of the iteration, and the weight-tying representation result of [[bai2019deep]] shows that tying does not reduce what a network of a given depth can represent. The looped transformer keeps the number of loops finite and task-dependent, which is what makes the number of steps a dial the task can turn.
- [[Recurrent networks]]: a looped transformer is a recurrent network whose recurrence is over applications of a transformer block, with the input injected at every step, as [[fan2025]] do; the input injection is what keeps the model connected to the original input as the loops accumulate.
- [[In-context learning as gradient descent]]: [[giannou2023]] show that a 13-layer looped transformer run recurrently implements iterations of stochastic gradient descent on a linear model, with the step size given as input, so the looped computer can run the very algorithm that in-context learning is sometimes read as; the construction is explicit weights, not a claim about what trained models do.
- [[RASP]] and [[RASP-L program]]: the $n$-RASP-L class of [[fan2025]] is the bridge between the two — a RASP-L program applied a number of times that depends on the input length, which is exactly what a looped transformer with an adaptive number of loops computes.
