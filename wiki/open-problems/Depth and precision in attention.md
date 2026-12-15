---
type: open-problem
summary: "How does the depth needed to follow a chain of pointers grow when both numerical precision and the number of cached tokens are bounded?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When a transformer has both a fixed number of bits per coordinate and a bounded number of cached tokens per layer, does the depth it needs to follow a $k$-hop chain of pointers multiply the cache-reachability and per-window bandwidth factors, or only reach their maximum?

## The question

The question asks how much depth a transformer needs to follow a chain of pointers when two resources are bounded at once: the numerical precision of its state and the number of tokens whose keys and values it may read at each layer. [[wang2026cache]] formalizes this with a cache of at most $s$ tokens per layer, $J$ heads of width $m$, and $q$ bits per coordinate, and studies $k$-hop permutation pointer chasing on $M$ tokens. Two mechanisms are visible separately. Cache reachability gives a factor $\lceil k/s\rceil$: each layer can add at most $s$ new positions to the query's reachable set, so following $k$ hops takes at least about $k/s$ layers. Output bandwidth gives a factor $\lceil\log_2 M/(J m q)\rceil$: the final query state must distinguish $M$ possible outputs while each layer carries at most $J m q$ bits from the context. The conjecture is that the two factors multiply; the unconditional bounds reach only their maximum.

No other paper in the wiki states this exact product-depth question as a conjecture. Wang isolates its proof as Open Problem 1 and lists the neighboring questions in Section 8 of [[wang2026cache]]. The response of [[xie2026expressivity]] to a related but different model — a frozen key-value cache with all context tokens retained — is summarized under "What is known" below.

The model is the following.

![[Cache-restricted transformer]]

The task is permutation pointer chasing, not the layered pointer chasing task of [[xie2026expressivity]].

![[Permutation pointer chasing]]

In [[wang2026cache]], the lower bounds restrict the cache controller in the following way.

![[Locality-respecting cache controller]]

[[wang2026cache]] states the conjecture in the following cache regime.

![[Cache size at most a quarter of the square root of the domain]]

The precise question this page records is the following conjecture of [[wang2026cache]].

![[The depth of pointer chasing is the product of cache reachability and bandwidth]]

> [!notation]
> - $M$ — the number of tokens of the permutation pointer-chasing input and the domain size of layered pointer chasing; [[wang2026cache]] writes it `n`, and [[xie2026expressivity]] writes it `m`.
> - $s$ — the maximum number of cached tokens per layer; the source writes it `s`.
> - $J$ — the number of attention heads; the source writes it `H`.
> - $q$ — the number of bits per coordinate of the finite state; the source writes it `p`, and the wiki reserves $p$ for the number of trainable parameters.
> - $c$ — the universal positive constant of [[The depth of pointer chasing is the product of cache reachability and bandwidth]].
> - $T$ — the number of loops of a frozen-KV looped transformer in [[xie2026expressivity]], or the number of stages in the random-cache analysis of [[wang2026cache]].
> - $z_t$ — the chain position after $t$ hops in [[Permutation pointer chasing]].
> - $a$ — the index of a window in [[Per-window distinguishability counting argument]].
> - $\mathcal{S}^{(l)}$ — the cache subset at layer $l$ of [[Cache-restricted transformer]].
> - $U$ — the cache support of an input permutation, the query position together with the union of the cached subsets over all layers: $\{0\}\cup\bigcup_{l=1}^{L}\mathcal{S}^{(l)}$.

## What is known

In the cache-restricted model of [[wang2026cache]], two unconditional depth bounds bracket the conjecture from opposite sides. The first is a lower bound that proves each of the two mechanisms separately, and therefore gives their maximum rather than their product.

![[Cache reachability and output bandwidth each force depth on pointer chasing]]

The proposition holds without the locality restriction on the cache controller. Its proof in [[wang2026cache]] uses the support-size bound of Lemma 4.1 for the cache-reachability term and the finite-precision state-counting bound of Lemma 4.2 for the output-bandwidth term, but it does not combine them across successive windows. The two bounds are recorded as partial evidence for the product conjecture, not as a proof of it.

The matching upper bound of [[wang2026cache]] comes from a constructive algorithm held in explicit weights, windowed pointer doubling together with a serial lookup strategy.

![[Cache-restricted transformers compute pointer chasing in windowed pointer-doubling depth]]

The upper bound of [[wang2026cache]] matches the conjectured product bound up to a multiplicative factor of $O(J\log s)$, which vanishes when $s=O(1)$ and $J=1$. The paper attributes the gap to the $\log_2(2s)$ factor of the inner pointer-doubling loop, not to the lower-bound argument. The construction works for every $1\leq s\leq M$, including outside the cache regime, and its controller is locality-respecting. In the standard LLM regime $J m q\geq\log_2 M$ the conjectured bandwidth factor is one, so the product bound would reduce to $\lceil k/s\rceil$ alone; the upper bound of the theorem still contains the $\log s$ factor.

The paper [[wang2026cache]] also proves that a broad class of counting arguments cannot improve the cache-reachability bound when the bandwidth factor is at most one.

![[Per-window distinguishability counting argument]]

![[Per-window counting cannot improve the cache-reachability depth bound]]

The barrier of [[wang2026cache]] is a statement about a proof technique, not about the depth of a particular model. It says that a per-window distinguishability counting argument saturates at $\lceil k/s\rceil$ when $J m q\geq\log_2 M$, because the per-window output lies in $[M]$ and so has at most $\log_2 M$ bits of capacity while one layer carries $J m q$ bits. The paper's Remark 3.7 and Section 8 say that stronger lower bounds in the standard LLM regime need arguments outside this class.

A different architecture studies a related but different pointer-chasing task. The frozen-KV looped transformer of [[xie2026expressivity]] computes the context keys and values once from the input embeddings and iterates only the query state against them; the cache retains all context tokens, so its size is the input length rather than a bounded $s$, and the resource counted is the number of loops $T$. Its lower bound is a two-party communication argument, which gives both a round bound and a bandwidth bound.

![[A frozen-KV looped transformer is a two-party communication protocol]]

On layered pointer chasing over a domain, in the size regime $T J m q=o(M/k^{2}-k\log M)$, the round bound of [[xie2026expressivity]] forces the frozen model to use at least as many loops as hops.

![[A frozen-KV looped transformer needs k loops for k-hop pointer chasing]]

A single constant-width, single-head parameter set of [[xie2026expressivity]] meets that lower bound in the frozen model with $k$ loops and uses $\lceil\log_2(k+1)\rceil$ loops in the standard looped model, which is fewer than $k$ for $k\geq 3$.

![[A frozen-KV transformer computes pointer chasing in logarithmically many loops]]

The lower bound of [[xie2026expressivity]] holds under the finite-precision tiled-softmax condition and in the size regime $T J m q=o(M/k^{2}-k\log M)$, the source's `THdp = o(m/k^2 - k log m)` with `H` heads, width `d`, precision `p` and domain size `m`; the source also writes the input length `n`. Its upper bound is proved at a number of bits logarithmic in the product of the hops and the domain size. Those results show that freezing the key-value cache forces a sequential round cost on pointer chasing while standard looping needs only logarithmically many loops; they do not bound a cache size $s$ or prove a product of a cache factor and a precision-bandwidth factor.

## What a solution would have to show

A complete solution to the question would settle the following points from [[wang2026cache]], of which the first is the one the paper says closes the conjecture.

1. **Close the probabilistic step $(\star)$ of Lemma 4.11.** For a uniformly random input permutation, the proof strategy of [[wang2026cache]] needs
   $$\mathbb{P}\left[z_{\tau_a-1}\in U \mid \text{the chain positions are pairwise distinct}\right]\leq\frac{\mathbb{E}[|U|]}{M-1},$$
   where $U$ is the cache support and $z_{\tau_a-1}$ is the chain position one step before the boundary of window $a$. The cache trace and the chain are both measurable with respect to the input permutation and need not be independent for an adaptive, label-sensitive controller; the naive union bound gives only $M/3$, which is too weak. The source proposes either a second-moment argument exploiting the cycle structure of a uniform permutation or a Yao-principle reduction against an explicit adversarial distribution on the permutation. Proving the inequality would turn the conjecture into a theorem in the regime $s\leq\sqrt{M}/4$; refuting it would require a counterexample or a different lower bound or algorithm.
2. **Extend the product bound beyond the cache regime.** The source's proof restricts the cycle structure of the reference permutation, which degrades when $s>\sqrt{M}/4$, and its adversarial construction needs $M\geq 4k$. Outside the regime only the max-bound is proved; whether the truth is the product, the max, or a smooth interpolation is Open Problem 2 of the source.
3. **Remove the locality restriction on the cache controller.** A fully adversarial controller could read positions outside the cache and leak information through its choices of $\mathcal{S}^{(l)}$. The source's Lemma 4.14 uses locality to make perturbations outside the cache support invisible; it suggests bounding the leakage per layer by $\log_2\binom{M}{s}$ bits and absorbing it into the bandwidth factor, which is Open Problem 4.
4. **Break the bandwidth barrier in the standard regime $J m q\geq\log_2 M$.** In that regime the conjectured product factor is one and the bound collapses to cache reachability, so a solution that speaks to practical model widths needs a different lower-bound technique. The source's Open Problem 3 lists three routes: translating unconditional communication-complexity lower bounds for pointer chasing into depth lower bounds without the MPC-conjecture reduction, counting the joint cache state whose capacity $s m q$ can exceed $J m q$ when $s>J$, and analyzing multi-output tasks whose output is $\Omega(J m q)$ bits per layer of coupled output (for example, requiring $\Omega(J m q/\log M)$ chain values as simultaneous outputs at layer $L$). The paper's Remark 4.22 records eight counting-based bypass attempts it examined, none of which escaped the barrier.
5. **Close the $O(J\log s)$ gap between the lower and upper bounds.** The upper bound of the windowed pointer-doubling construction has a $\log_2(2s)$ factor that the conjectured lower bound does not. This is Open Problem 5 of the source.
6. **Go beyond the stylized model and the hardcoded experiments.** The source's Open Problems 6 to 9 ask for soft compression such as value quantization or token merging, for structured or adversarial inputs instead of a uniform random permutation, for validation on multi-hop NLP benchmarks with trained models, and for other reasoning tasks such as Boolean formula evaluation, tree lookups and graph reachability. The paper's own experiments hardcode explicit weights on the 16-token instance and simulate windowed pointer doubling without training, so they verify the constructive upper bounds rather than the depth of trained transformers.

## Approaches tried

- **Reachability and finite-precision counting** ([[wang2026cache]], Lemmas 4.1 and 4.2, Proposition 4.4). This is the approach behind the unconditional max-bound: a per-layer support bound gives the cache-reachability term, and counting reachable query states gives the output-bandwidth term. It went as far as the maximum of the two terms in every parameter range, without assuming locality, and stopped at their product because the two counts are taken separately rather than over successive windows.
- **Sequential windows and exit-based distinguishability** ([[wang2026cache]], Lemmas 4.11 and 4.14–4.19, and the proof strategy after Lemma 4.19). This is the source's route to the product conjecture. It partitions the chain into $\lceil k/s\rceil$ windows, constructs a permutation whose chain exits the cache support inside each window, and then counts how many distinct window outputs must be distinguished from a common pre-window query state. It reaches the conjectured product with constant $c=1/2$ for $M\geq 100$ and a non-trivial bandwidth factor, modulo the probabilistic step $(\star)$; it stops at that unproven joint-distribution step and at the cycle-structure restriction $s\leq\sqrt{M}/4$. A restricted unconditional version works only in the sub-regime $s\cdot 2^{m q}<8$ under a query-only controller, where a cache-coverage count contradicts the layer budget (Remark 4.13).
- **Windowed pointer doubling and serial lookup** ([[wang2026cache]], Theorem 3.2 and Section 6). This is the constructive upper-bound approach: a serial chain-tracking algorithm costs one pointer lookup per hop, while pointer doubling inside windows of size $s$ trades cache size for depth. It reaches the matching upper bound up to $O(J\log s)$ and is verified by hardcoded weights on the 16-token task and by simulations of windowed doubling; it stops at the logarithmic gap and provides no lower bound.
- **Frozen-KV communication protocols** ([[xie2026expressivity]], Lemma 1 and Theorems 4 and 5). Here the context cache is frozen at the input rather than bounded in size, and each loop is simulated by one round of a two-party communication protocol carrying $O(Jdp)$ bits. The round bound forces $k$ loops on layered pointer chasing under the size regime of that result, while a matching explicit construction uses $k$ loops frozen and $\lceil\log_2(k+1)\rceil$ loops standard at precision logarithmic in the product of hops and domain size. It went as far as a tight loop-count separation between frozen and standard looping; it stops at a different resource and task, since it does not bound the number of cached tokens or multiply a cache factor by a precision-bandwidth factor, and its trained experiments test small models on synthetic tasks.
- **Per-window counting barrier** ([[wang2026cache]], Definition 3.5, Theorem 3.6, Remarks 4.21 and 4.22). This approach characterizes a class of lower-bound proofs and shows that the whole class saturates at $\lceil k/s\rceil$ when $J m q\geq\log_2 M$; the proof is immediate from the per-window output lying in $[M]$. It went as far as ruling out the entire per-window distinguishability class in the standard LLM regime and checking eight alternative counting routes; it stops because it is a barrier, not a depth lower bound, leaving the communication-complexity lifting, joint-state counting and multi-output tasks as open avenues.
- **Random-cache error analysis** ([[wang2026cache]], Theorems 3.8 and 3.9, Corollary 3.10). This approach analyzes the joint success probability of windowed pointer doubling over logarithmically many stages under random cache selection. It proves for oblivious caches an upper bound equal to $s/(M-T)$ raised to the $T$-th power plus $2T^{3}/M$, which decays exponentially in the number of stages in the sub-regime where the main term dominates the error term (precisely when $s$ raised to the $T$-th power is at least $2T^{3}$ times $M$ raised to the $T-1$ power), and for adaptive locality-respecting caches an upper bound $s/M$ attained by an explicit chain-tracking controller, with an adaptive-versus-oblivious separation. It went as far as quantitative matching upper and lower bounds and a qualitative explanation of the empirical hallucination cliff; it stops at a fixed windowed-doubling algorithm on a uniformly random permutation, so it does not bound the depth of an arbitrary cache-restricted transformer, and its own experiments at $M=16$ lie outside the asymptotic tight regime.
