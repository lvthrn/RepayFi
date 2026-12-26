// RepayFi auto-earn keeper (testnet).
// One tick: read allocator weights + guard, accrue backed yield into the
// vault (admin pulls real mTBILL), route yield into margin self-repayment.
// Dry-run by default; pass --execute to send transactions.
// Env: STELLAR_BIN, SOURCE, VAULT, MARGIN, ALLOCATOR, USER, MODE,
//      YIELD_AMOUNT (stroops), SPREAD_BPS
import { execFileSync } from 'node:child_process';
const bin = process.env.STELLAR_BIN || `${process.env.HOME}/workspace/tools/stellar`;
const source = process.env.SOURCE || 'orbit-testnet';
const vault = process.env.VAULT || 'CAJPOYZDHNRV4UAYNGFVEPLVXYDALGEADJHRWG26VPMGKXA23SWNX2RR';
const margin = process.env.MARGIN || 'CCBQNCXGUDJITYLATZX52J2FY33WESSTWUMWKO7D4GOF7U3PIBFPR62K';
const allocator = process.env.ALLOCATOR || 'CDMTTGWFF4QX4VVLZMXXTXH5BAYTGB2RRAIR3OLRTWOIV3M5WFPCLJDD';
const user = process.env.USER || 'GD22NLRFQKQIAE2Q3QNH7C37AQVLBSPUV443QQEHCQAAUADDEYKMGHUV';
const mode = process.env.MODE || 'Edge';
const yieldAmount = process.env.YIELD_AMOUNT || '100000';
const spreadBps = process.env.SPREAD_BPS || '200';
const execute = process.argv.includes('--execute');
function invoke(id, fn, args = [], send = false) {
  // --no-cache on sends: Blend emissions keys (EmisData) enter the
  // footprint only when the emission index rolls; a cached simulation
  // footprint without them fails on-chain with storage exceeded_limit
  // (23 Dec 2026 tick). Fresh simulation + one retry on that error.
  for (let attempt = 0; ; attempt++) {
    const a = ['contract','invoke','--id',id,'--source',source,'--network','testnet'];
    if (send) a.push('--send=yes','--no-cache');
    a.push('--',fn,...args);
    try {
      const out = execFileSync(bin,a,{encoding:'utf8'});
      return out.trim().split('\n').at(-1);
    } catch (e) {
      const err = String(e.stderr || e.message || '');
      if (send && attempt === 0 && /exceeded_limit|footprint/i.test(err)) {
        console.error(`footprint stale on ${fn}, retrying once with fresh simulation`);
        continue;
      }
      throw e;
    }
  }
}
const weights = invoke(allocator,'weights',['--mode',mode]);
const assets = invoke(vault,'total_assets');
const nav = invoke(vault,'nav');
const hf = invoke(margin,'health_factor',['--user',user]);
const guard = invoke(allocator,'guard_unwind',['--spread_bps',spreadBps,'--health_factor',hf.replaceAll('"','')]);
const selfRepay = invoke(margin,'self_repay',['--user',user]);
// repay_from_yield pulls borrow_asset from admin, so admin must hold
// BlendUSDC. Check up front: fail loud instead of accruing yield first
// and then dying on repay (HostError #10, 20 Dec 2026 ticks).
const borrowAsset = process.env.BORROW_ASSET || 'CAQCFVLOBK5GIULPNZRGATJJMIZL5BSP7X5YJVMGCPTUEPFM4AVSRCJU';
const adminBorrowBal = Number(invoke(borrowAsset,'balance',['--id',user]).replaceAll('"',''));
console.log(JSON.stringify({mode,weights:JSON.parse(weights),vault_assets:assets,nav,health_factor:hf,spread_bps:spreadBps,guard_unwind:guard,self_repay:selfRepay,yield_amount:yieldAmount,admin_borrow_balance:adminBorrowBal,execute},null,2));
if (execute && selfRepay === 'true' && adminBorrowBal < Number(yieldAmount)) {
  console.error(`admin BlendUSDC balance ${adminBorrowBal} < yield tick ${yieldAmount}; top up admin first (borrow against XLM collateral on Blend TestnetV2), tick aborted before accrue`);
  process.exit(1);
}
if (!execute) { console.log('dry-run: pass --execute to accrue yield and self-repay'); process.exit(0); }
const hfNum = Number(hf.replaceAll('"',''));
if (hfNum < 12500000) {
  console.log('auto-deleverage: HF below 1.25, repaying 10x yield tick');
  console.log('repay_from_yield', invoke(margin,'repay_from_yield',['--user',user,'--amount',String(Number(yieldAmount)*10)],true));
} else if (guard === 'true') {
  console.log('guard unwind: routing yield to debt repayment only');
} else {
  console.log('accrue_yield', invoke(vault,'accrue_yield',['--amount',yieldAmount],true));
}
if (hfNum >= 12500000) console.log('repay_from_yield', invoke(margin,'repay_from_yield',['--user',user,'--amount',yieldAmount],true));
console.log('position', invoke(margin,'position',['--user',user]));
