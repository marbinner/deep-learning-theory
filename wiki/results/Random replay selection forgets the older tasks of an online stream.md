---
type: result
summary: In an online stream with no task boundaries, random replay-buffer selection forgets older tasks at the cost of recent ones; on disjoint MNIST both gradient selections beat it at every buffer size, on disjoint CIFAR-10 only GSS-Greedy does.
rigor: empirical
provenance: published
source: "[[aljundi2019gradient]]"
locator: "Section 4, Tables 1-3 and Figure 4"
assumes: ["[[Permuted MNIST]]", "[[CIFAR-10]]", "[[Stochastic gradient descent (definition)]]"]
about: ["[[Catastrophic forgetting]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, objective, regime]
review: draft
---

[[aljundi2019gradient]] study buffer population in the online continual learning setting, where examples arrive one at a time from a non-stationary stream with no task boundaries and no i.i.d. assumption, on three benchmarks: disjoint MNIST (five tasks of two labels each, 1k examples per task), permuted MNIST (ten pixel permutations, 1k examples per task, the paper's 1k following the scheme of GEM, which it cites) and disjoint CIFAR-10 (five tasks of two labels each, 2k examples per task). All experiments use a shared head, a fixed batch size of 10 and the SGD optimizer. The accuracy of the random selection baseline shows the difficulty of this setting: on disjoint CIFAR-10 its accuracy on the first three tasks is near zero at the end of the stream, because the buffer it holds at the end is composed of very few samples from the first tasks (24 samples from each of the first three) but many from the recent ones (127 and 849 from the last two); as the source puts it, it forgets less the more recent task at the cost of older ones. On disjoint MNIST, both gradient-based selections beat the random baseline at every buffer size tried (Table 1: at buffer 300, GSS-IQP 75.9 and GSS-Clust 75.7 against 37.5, and GSS-Greedy 82.6). On disjoint CIFAR-10 the tables do not support a uniform reading: GSS-Greedy outperforms the random baseline on average (33.56 against 28.6), but GSS-Clust does not (22.5), and on the early tasks neither keeps the accuracy the random baseline reaches on the recent tasks (GSS-Clust 9.97 on T4 against the random baseline's 52.18). The paper's contribution list says its method is "on par with, or better than, the previous methods" while requiring no i.i.d. assumptions or task boundaries (Section 1 of the source); in its comparison with the task-boundary methods it reports that its method "performs similarly" (Section 4.4).

```quote
The performance of the random baseline Rand clearly indicates the difficulty of this setting. [...] As such, it forgets less the more recent task at the cost of older ones.
```

## Method

The three benchmarks are streamed online, one example at a time, with no information about task boundaries and a shared head over all tasks, which the source says is much more challenging than the multi-head used in the work it compares against (Section 4 of the source). The networks are a two-layer neural network with 100 neurons each on the MNIST benchmarks and a ResNet-18 on CIFAR-10, trained with SGD at a learning rate of 0.05 on the MNIST benchmarks and 0.01 on CIFAR-10. The wiki has no page for ResNet, so the note names the multilayer perceptron of the MNIST benchmarks as its architecture and the ResNet-18 of the CIFAR-10 half is left unnamed here. The buffer holds 300 examples on permuted MNIST; on disjoint CIFAR-10 the source does not report the buffer size it used, only that it "couldn't get sensible performance for the studied methods with buffer size smaller than 1k"; all results are averaged over three random seeds. The tables of the source report the test accuracy on each task at the end of the data stream.

## Remarks

- The result is empirical, and the source does not report the initialization of the network or the sizes at which the experiments run beyond the layer widths and learning rates given above.
- The accuracies reported are lower than state-of-the-art numbers reported with task boundaries or a multi-head readout; the source attributes this to the strict online setting itself, and compares only within that setting.
- The gradient-based selection methods of the source are the subject of that paper; this note reports what the source observed about forgetting in its setting, with the random selection as the baseline that shows it.
- The source also reports that under imbalanced streams in which one task has an order of magnitude more examples than the rest, reservoir sampling loses the under-represented tasks while the gradient-based selections improve on it by up to 15% on average (Section 4.3 of the source); that is a separate finding.
