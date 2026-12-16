---
type: concept
summary: "When depth can and cannot be traded for width in self-attention networks."
home: "[[Expressivity]]"
prerequisites: ["[[Transformers]]", "[[Expressivity of transformers]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Whether a transformer can trade width for depth depends on the task and on how the input is tokenized: constant depth with width linear in the graph size suffices for some graph tasks and needs nearly quadratic width for others, while fixed depth with polynomial width and weights computable in logarithmic space stays inside uniform `TC0`, so logarithmic depth is needed for regular language recognition and connectivity outside that class.

**Depth-to-width tradeoff in transformers** is the question of how the number of layers and the width of a transformer substitute for each other as the input grows. The standard fixed-depth, log-precision transformer is confined to uniform [[TC0]] ([[Circuit complexity of transformers]]), so a task outside that class seems to need either more depth or more width — or a different input encoding. Two lines of work measure the two directions on concrete tasks. [[yehudai2025depth]] keep the architecture shallow and let the width grow with the graph size, and find that several graph tasks become solvable by constant-depth, linear-width transformers while others require nearly quadratic width. [[merrill2025little]] keep the width fixed or polynomially growing with input length and let the depth grow logarithmically by repeating a block of layers, and show that such universal transformers recognize regular languages and solve graph connectivity, whereas a fixed-depth transformer whose width is at most polynomial and whose weights are computable in logarithmic space remains in uniform `TC0`. They define width and the input length differently, as the comparison below explains.

## Intuition

A transformer layer performs two kinds of work at once. Self-attention mixes information across positions in parallel, and the position-wise network computes a function of each token separately. Depth is sequential computation: each layer reads what the previous layer wrote into the residual stream, so a chain of layers can run one step of an algorithm per layer. Width is the amount of information a token can carry between those steps. When the input gives each graph node one token whose input vector is a whole adjacency row, linear width lets every token carry the node's entire neighborhood, and a shallow attention layer can gather all the rows needed for a local or sparse task. That is the mechanism behind the positive results of [[yehudai2025depth]]. For tasks that mix global structure over dense graphs, such as verifying an Eulerian cycle given path fragments, constant depth still leaves the attention layers with only a fixed number of rounds of communication, and, conditional on the one-versus-two-cycle conjecture (Conjecture 2.4 of Sanford et al., 2024b), the lower bound says width must grow nearly quadratically with the graph size.

The other direction uses the circuit view. A fixed-depth transformer with logarithmic precision can be simulated by constant-depth threshold circuits of polynomial size, even if its width grows polynomially with the input length and its weights are computable in logarithmic space ([[merrill2025little]], Theorem 3; [[Circuit complexity of transformers]]). Therefore a fixed-depth transformer whose weights are computable in logarithmic space cannot leave `TC0` just by growing its width polynomially: a task outside that class needs width to grow superpolynomially at fixed depth, or needs depth to grow with the input length. When a block of layers is repeated $\Theta(\log N)$ times, as in a [[Looped transformers|looped or universal transformer]], the same fixed weights can run a parallel reduction or a doubling algorithm for $\log N$ rounds; the log-depth results of [[merrill2025little]] build exactly such reductions, for the transition monoid of a finite automaton and for graph reachability. Depth is then the resource that buys an unbounded number of sequential steps, at the cost of a larger input sequence or more padding tokens in the connectivity construction.

If width replaces depth on a graph task, one expects shallow-wide models to match deep-narrow models at the same parameter count while running faster on parallel hardware; the experiments of [[yehudai2025depth]] test this on small graphs. If depth is the resource for sequential state tracking, one expects depth to grow logarithmically with the effective context length and width exponentially with it; the experiments of [[merrill2025little]] find that pattern on the $A_5$ task.

## The smallest model that shows it

For the graph-task side, the smallest positive example is a two-layer self-attention transformer with embedding dimension linear in the graph size, recorded in [[A two-layer linear-width transformer solves the one-versus-two-cycle problem]]. Its mechanism is simple enough to see in one paragraph: the one-versus-two-cycle graph has only $N$ edges, so attention can gather all edges into one token and the unrestricted per-token MLP decides the cycle structure from that token. The matching lower bound in [[Two-cycle detection with node-adjacency tokens requires linear width times precision times heads times depth]] says that with adjacency-row tokens, detecting a single directed two-cycle requires either width times precision times heads times depth to grow linearly with the graph size if the transformer has residual connections, or width times precision times heads to grow linearly if it has none (Theorem 4.2).

For the depth side, the smallest example is a single repeated transformer block applied $\lceil\log_2 N\rceil$ times. In [[Log-depth universal transformers recognize regular languages with width depending only on the automaton]], the repeated block performs $8$ layers at each level of a binary tree over the input symbols and multiplies the transition-monoid elements of adjacent subtrees; the width depends on the automaton and not on the string length. In [[A log-depth universal transformer solves graph connectivity with fixed width]], a repeated block alternates between binary and ternary reachability predicates, using $N^2$ adjacency tokens and $N^3$ padding tokens as scratch space while the model dimension and feedforward width stay fixed. Both constructions use [[Saturated transformer (definition)|averaging-hard attention]] and [[Masked pre-norm|masked pre-norm]] to read and overwrite cells of the residual stream across repetitions.

## Formal statement

**Graph tasks with node-adjacency tokens.** In the setting of [[yehudai2025depth]], each graph node is one token whose input vector is a row of the adjacency matrix ([[Node-adjacency tokenization]]). The upper bounds in this setting use a transformer with an [[Arbitrary per-token MLP|arbitrary per-token MLP]] and [[Logarithmic bit precision of transformer values|logarithmic bit precision]].

![[A two-layer linear-width transformer solves the one-versus-two-cycle problem]]

![[Two-cycle detection with node-adjacency tokens requires linear width times precision times heads times depth]]

![[A linear-width transformer computes powers of an adjacency matrix]]

![[Eulerian cycle verification needs near-quadratic width under the one-versus-two-cycle conjecture]]

**Log-depth universal transformers.** In the setting of [[merrill2025little]], a $(s,r,u)$-universal transformer ([[Universal transformer (definition)]]) repeats a block of layers $\Theta(\log N)$ times, uses averaging-hard attention ([[Saturated transformer (definition)]]), masked pre-norm ([[Masked pre-norm]]), a beginning-of-sequence token without positional encodings ([[Beginning-of-sequence token without positional encodings]]), and $q$-precise arithmetic with $q=c\log N$ ([[Logarithmic-precision arithmetic]], [[p-precise operation]]). The depth grows logarithmically in the input length ([[Logarithmic depth in the input length]]).

![[Log-depth universal transformers recognize regular languages with width depending only on the automaton]]

![[A log-depth universal transformer solves graph connectivity with fixed width]]

**The width-only circuit bound.** For a fixed-depth transformer whose width grows at most polynomially with the input length and whose weights are computable in logarithmic space, the simulation bound closes the loop on the width side.

![[Fixed-depth polynomial-width transformers with log-space weights lie in uniform TC0]]

## Evidence and limits

The theoretical results are constructions or lower bounds for idealised models, not statements about standard trained transformers. The model of [[yehudai2025depth]] assumes an arbitrary per-token MLP and logarithmic bit precision throughout its theorems (Sections 3.1); node-adjacency tokenization is the setting its primary results use and Theorem 4.2 assumes it explicitly, while Section 6.3 also compares edge-list and Laplacian-eigenvector tokenizations; the source notes that its MLP size is at most polynomial in the graph size in its constructions (Section 3.1). The Eulerian-cycle lower bound is conditional on the cited one-versus-two-cycle conjecture, and the unconditional two-cycle lower bound relies specifically on adjacency-row tokenization (Section 4.2). The log-depth constructions of [[merrill2025little]] use rational parameters, averaging-hard attention, masked pre-norm, and $q$-precise arithmetic; their widths are constants (or functions of the automaton) but their input sequences include polynomial numbers of adjacency and padding tokens for connectivity (Theorem 2 and Appendix D). The fixed-depth width bound of Theorem 3 requires the weights to be computable in logarithmic space and does not cover superpolynomial width.

The empirical evidence is narrower. For graph tasks, the experiments of [[yehudai2025depth]] compare five depth-width pairs at about $100{,}000$ parameters on graphs with $50$ or $100$ nodes, average over $3$ random seeds, and report similar loss and accuracy with faster training and inference for the shallow-wide models. The source does not report the optimizer or loss function, and this fixed-parameter comparison does not test larger parameter counts or other tasks. The source separately measures critical width for one-layer models on 4-cycle and triangle counting with graphs of $50$ to $400$ nodes and widths of $100$ to $800$ (Section 6.2), and compares adjacency-row, edge-list, and Laplacian-eigenvector tokenizations on three OGB molecular datasets (Section 6.3).

![[Shallow-wide transformers match deep-narrow transformers on graph tasks at fixed parameter count]]

For regular language recognition, the experiments of [[merrill2025little]] sweep depth with width fixed at $512$ and width with depth fixed at $6$ on the $A_5$ task, with a length curriculum whose maximum power $2^i$ is $128$ in the original depth and width sweeps and $512$ in the added depth runs, accuracy measured at token indices up to $1024$, and best-run aggregation across seeds. The fitted depth slope $4.8$ lies between the theoretical coefficients $4$ and $8$ derived from the constructions, and the width fit shows the effective context length growing only logarithmically with width, equivalently width growing exponentially with effective context length; the source notes that these are non-universal transformers and were not run with weight-tied looped transformers.

![[On A5 state tracking depth grows logarithmically with effective context length while width grows exponentially]]

In [[yehudai2025depth]], width is the embedding dimension per token and the input has $N$ tokens each an $N$-bit adjacency row, so linear width means total input size $O(N^2)$ bits for $N$ nodes; in [[merrill2025little]], width in the fixed-depth circuit bound counts model dimension or padding tokens, while the log-depth connectivity construction uses a fixed model dimension on an input of $N^2+N^3+u+v$ tokens, where $u$ and $v$ are the source and target vertices written in unary.

> [!notation]
> - $N$ — the size of the input: the number of graph nodes for graph tasks and the input sequence length for language tasks; the sources write it `n`.
> - $q$ — the bit precision of the values; the sources write it `p`.
> - $c$ — the constant such that $q=c\log_2 N$.
> - $r$ — the number of layers in the repeated block of a universal transformer.
> - $u$ — the source vertex of a graph connectivity task; the sources write it `s`.
> - $v$ — the target vertex of a graph connectivity task; the sources write it `t`.

## Relation to other ideas

The depth side is a special case of [[Looped transformers]]: a universal transformer repeats a block of layers, and the constructions of [[merrill2025little]] use weight tying to turn logarithmic loop depth into a uniform algorithm. The regular-language construction is a transformer version of the binary-tree reduction that [[A looped transformer composes n group elements in logarithmic depth]] records for iterated group products; the graph-connectivity construction is the same doubling idea applied to reachability predicates.

The width side is about [[Expressivity of transformers]] rather than learnability. The positive results are existence proofs with chosen weights, and the empirical results are on small synthetic tasks and three OGB molecular datasets. The circuit bound belongs with [[Circuit complexity of transformers]], where fixed-depth, log-precision transformers are simulated by uniform `TC0`, and the lower bounds belong with the communication-complexity view of attention: a fixed number of layers gives a fixed number of communication rounds, and width is what bounds the message size in each round.
