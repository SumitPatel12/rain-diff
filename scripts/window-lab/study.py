"""One unmeasured launch per binary followed by five shuffled blocks."""
from run import *
dest=lab/'measured'
dest.mkdir(exist_ok=True)
startup=['base','early','git','early+git','early+git+gutter']
variants=startup+['gutter','double','wide']
for name in variants:
    run('xl',name,lab/f'warm-{name}.log',True)
rand=random.Random(175)
for i in range(5):
    for tier, choices in [('xl',variants),('l',startup)]:
        for name in rand.sample(choices,len(choices)):
            short = tier=='l' or name in ('early','git')
            run(tier,name,dest/f'{tier}_{name}_{i}.log',short)
