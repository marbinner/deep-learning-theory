---
type: paper
title: "No free lunch theorems for optimization"
authors: ["David H. Wolpert", "William G. Macready"]
year: 1997
venue: "IEEE Transactions on Evolutionary Computation, vol. 1, no. 1, pp. 67--82"
doi: 10.1109/4235.585893
summary: "The paper that states the No Free Lunch theorems for search: averaged over all objective functions on a finite search space, every non-repeating search algorithm performs the same."
review: draft
---

## What it shows

- Develops a framework that relates optimization algorithms to the problems they solve, and proves No Free Lunch theorems for it: for any two algorithms, any performance measure of the cost values observed, any number of distinct evaluations and any value of the measure, the number of objective functions on which one algorithm reaches that value equals the number on which the other does, when the objective functions range over all functions from a finite search space to a finite set of cost values (as restated and used by later papers; the original statement could not be read, see Limits).
- Gives a geometric interpretation of what it means for an algorithm to be well suited to an optimization problem: average performance is determined by how aligned the algorithm is with the distribution over problems (abstract).
- Applies the theorems to information-theoretic aspects of optimization and to benchmark measures of performance, discusses time-varying problems, and shows that a priori "head-to-head" minimax distinctions between algorithms can exist despite the uniformity the theorems enforce (abstract).

## Limits

- The journal version is closed access and arXiv has no rendering of it, so `dlt verify` cannot compare a quote with it and no page of this change cites it in its text: the theorems it states are quoted from the restatements in [[alabert2014nfl]] and [[igel2003recent]], which the tool can read, and this note records the paper those restatements attribute them to.
- The theorems concern non-repeating black-box search on finite spaces with a uniform distribution over all objective functions; the paper itself states that no claims are made about how well search algorithms work in practice (introduction, as quoted in the sources that restate it).
