---
type: paper
title: "Memory Bounds for Continual Learning"
authors: ["Xi Chen", "Christos Papadimitriou", "Binghui Peng"]
year: 2022
venue: "2022 IEEE 63rd Annual Symposium on Foundations of Computer Science (FOCS)"
arxiv: "2204.10830"
summary: Studies the bit memory needed by a PAC continual learner over a sequence of realizable binary tasks, proving a linear-in-tasks lower bound for one pass and memory-efficient multi-pass improper algorithms.
review: draft
---

## What it shows

- **Continual PAC model.** A hypothesis class $\mathcal{C}$ of VC dimension $V$ over a finite data universe whose points are described by $c_b$ bits faces $k$ tasks, each a distribution over the input space and binary labels; a single hypothesis is consistent with every task. A continual learner has $M$ bits of memory, may draw arbitrarily many samples from each task in sequence, updates the memory state, and finally outputs a function with error at most $\varepsilon$ on every task with probability at least $1-\delta$ (Definition 2.5 and Section 1.1).
- **Linear memory lower bound.** Theorem 1.1 shows that for a sufficiently large constant $C_0$, for every $\varepsilon \in (0, 0.01]$ and positive integers $k,V,c_b$ with $c_b \ge C_0\log(kV/\varepsilon)$, there is a hypothesis class of VC dimension $2V$ such that any (even improper) $(\varepsilon, 0.01)$-continual learner over $k+1$ tasks requires $\Omega(k V c_b / \varepsilon)$ bits of memory.
- **Multiple passes reduce memory.** Theorem 1.2 gives an improper $q$-pass learner with memory $(k/\varepsilon)^{2/q} V c_b$ times a polynomial factor in $q$ and $\log(k/\varepsilon)$, and sample complexity $(k/\varepsilon)^{4/q} (k+V)/\varepsilon$ times a polynomial factor in $q$ and $\log(kV/\varepsilon)$; for $q \ge 4\log(k/\varepsilon)$ the memory is $V c_b$ times a polylogarithmic factor in $kV/\varepsilon$ (Theorem 1.2 and Section 1.1).
- **Proper learners need almost as much as one pass.** Theorem 1.3 gives a class, for $\varepsilon\in(0,1/4]$ and $V\ge C_0 q$, $c_b\ge C_0\log(kV/(q\varepsilon))$, where any proper $q$-pass learner over $2k$ tasks requires roughly $k V c_b / (q^{3} \varepsilon)$ bits, up to logarithmic factors, giving an exponential separation between proper and improper continual learning in $q$ (Theorem 1.3 and Section 1.1).

> [!notation]
> - $V$ — the VC dimension (or half of it) of the hypothesis class; the source writes `d`.
> - $c_b$ — the number of bits needed to describe one data point; the source writes `b`.
> - $M$ — the number of bits of memory of the continual learner; the source writes `m`.
> - $\varepsilon$ — the error tolerance on every task; the source writes `\epsilon`.
> - $\delta$ — the failure probability.
> - $q$ — the number of passes over the task sequence; the source writes `c`.
> - $\mathcal{C}$ — a hypothesis class.
> - $C_0$ — a sufficiently large constant independent of the other parameters.

## Limits

- Memory is counted in bits of a finite state, not in retained examples; the letter $c_b$ is the number of bits needed to describe one data point, and no example-addressable replay buffer is modelled (Remark 2.7).
- The tasks are arbitrary realizable binary classification distributions consistent with a common hypothesis, not tasks generated from a shared latent subspace that rotates, and the lower bound is over worst-case hypothesis classes and sequences (Theorem 1.1).
- The learner may draw arbitrarily many samples from each task during its pass, and the multi-pass algorithm is a multiplicative-weights boosting procedure; the paper does not analyze gradient descent or a neural network (Theorems 1.2–1.3).
- The results separate one-pass from $c$-pass learning and proper from improper learners; they do not give a finite-sample error rate as a function of the number of stored examples or the rate of task drift.
