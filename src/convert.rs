use bitcoin::{Address, BlockHash, Txid};
use lightning_block_sync::http::JsonResponse;
use std::convert::TryInto;
use std::str::FromStr;

pub struct FundedTx {
	pub changepos: i64,
	pub hex: String,
}

impl TryInto<FundedTx> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<FundedTx, Self::Error> {
		Ok(FundedTx {
			changepos: self.0["changepos"].as_i64().unwrap(),
			hex: self.0["hex"].as_str().unwrap().to_string(),
		})
	}
}

pub struct RawTx(pub String);

impl TryInto<RawTx> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<RawTx, Self::Error> {
		Ok(RawTx(self.0.as_str().unwrap().to_string()))
	}
}

/// The subset of `gettransaction`'s response we care about - the raw transaction itself.
pub struct WalletTx(pub String);

impl TryInto<WalletTx> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<WalletTx, Self::Error> {
		let hex = self.0["hex"].as_str().ok_or("expected a hex-encoded transaction")?;
		Ok(WalletTx(hex.to_string()))
	}
}

pub struct SignedTx {
	pub complete: bool,
	pub hex: String,
}

impl TryInto<SignedTx> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<SignedTx, Self::Error> {
		Ok(SignedTx {
			hex: self.0["hex"].as_str().unwrap().to_string(),
			complete: self.0["complete"].as_bool().unwrap(),
		})
	}
}

pub struct NewAddress(pub String);
impl TryInto<NewAddress> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<NewAddress, Self::Error> {
		Ok(NewAddress(self.0.as_str().unwrap().to_string()))
	}
}

pub struct FeeResponse {
	pub feerate_sat_per_kw: Option<u32>,
	pub errored: bool,
}

impl TryInto<FeeResponse> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<FeeResponse, Self::Error> {
		let errored = !self.0["errors"].is_null();
		Ok(FeeResponse {
			errored,
			feerate_sat_per_kw: match self.0["feerate"].as_f64() {
				// Bitcoin Core gives us a feerate in BTC/KvB, which we need to convert to
				// satoshis/KW. Thus, we first multiply by 10^8 to get satoshis, then divide by 4
				// to convert virtual-bytes into weight units.
				Some(feerate_btc_per_kvbyte) => {
					Some((feerate_btc_per_kvbyte * 100_000_000.0 / 4.0).round() as u32)
				},
				None => None,
			},
		})
	}
}

pub struct MempoolMinFeeResponse {
	pub feerate_sat_per_kw: Option<u32>,
	pub errored: bool,
}

impl TryInto<MempoolMinFeeResponse> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<MempoolMinFeeResponse, Self::Error> {
		let errored = !self.0["errors"].is_null();
		assert_eq!(self.0["maxmempool"].as_u64(), Some(300000000));
		Ok(MempoolMinFeeResponse {
			errored,
			feerate_sat_per_kw: match self.0["mempoolminfee"].as_f64() {
				// Bitcoin Core gives us a feerate in BTC/KvB, which we need to convert to
				// satoshis/KW. Thus, we first multiply by 10^8 to get satoshis, then divide by 4
				// to convert virtual-bytes into weight units.
				Some(feerate_btc_per_kvbyte) => {
					Some((feerate_btc_per_kvbyte * 100_000_000.0 / 4.0).round() as u32)
				},
				None => None,
			},
		})
	}
}

pub struct BlockchainInfo {
	pub latest_height: usize,
	pub latest_blockhash: BlockHash,
	pub chain: String,
}

impl TryInto<BlockchainInfo> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<BlockchainInfo, Self::Error> {
		Ok(BlockchainInfo {
			latest_height: self.0["blocks"].as_u64().unwrap() as usize,
			latest_blockhash: BlockHash::from_str(self.0["bestblockhash"].as_str().unwrap())
				.unwrap(),
			chain: self.0["chain"].as_str().unwrap().to_string(),
		})
	}
}

pub struct ListUnspentUtxo {
	pub txid: Txid,
	pub vout: u32,
	pub amount: u64,
	pub address: Address,
}

pub struct ListUnspentResponse(pub Vec<ListUnspentUtxo>);

impl TryInto<ListUnspentResponse> for JsonResponse {
	type Error = &'static str;
	fn try_into(self) -> Result<ListUnspentResponse, Self::Error> {
		let utxos = self
			.0
			.as_array()
			.unwrap()
			.iter()
			.map(|utxo| ListUnspentUtxo {
				txid: Txid::from_str(&utxo["txid"].as_str().unwrap().to_string()).unwrap(),
				vout: utxo["vout"].as_u64().unwrap() as u32,
				amount: bitcoin::Amount::from_btc(utxo["amount"].as_f64().unwrap())
					.unwrap()
					.to_sat(),
				address: Address::from_str(&utxo["address"].as_str().unwrap().to_string())
					.unwrap()
					.assume_checked(), // the expected network is not known at this point
			})
			.collect();
		Ok(ListUnspentResponse(utxos))
	}
}
