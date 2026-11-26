use tonic::{Request, Response, Status};
use zerpto_proto::order::v1::{
    purchase_orders_server::PurchaseOrders, BatchGetPurchaseOrderLinesRequest,
    BatchGetPurchaseOrderLinesResponse, BatchGetPurchaseOrdersRequest,
    BatchGetPurchaseOrdersResponse, PurchaseOrder, PurchaseOrderStatus,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl PurchaseOrders for Stub {
    async fn batch_get_purchase_order_lines(
        &self,
        _request: Request<BatchGetPurchaseOrderLinesRequest>,
    ) -> Result<Response<BatchGetPurchaseOrderLinesResponse>, Status> {
        Err(Status::unimplemented("not used by payment"))
    }

    async fn batch_get_purchase_orders(
        &self,
        request: Request<BatchGetPurchaseOrdersRequest>,
    ) -> Result<Response<BatchGetPurchaseOrdersResponse>, Status> {
        self.peer()?;
        let orders = request
            .into_inner()
            .purchase_order_ids
            .into_iter()
            .filter_map(|id| {
                let vendor = [
                    (Fixture::PurchaseOrder, Fixture::Vendor),
                    (Fixture::OtherPurchaseOrder, Fixture::OtherVendor),
                ]
                .into_iter()
                .find(|(order, _)| order.uuid().to_string() == id)?
                .1;
                Some(PurchaseOrder {
                    purchase_order_id: id,
                    vendor_id: vendor.uuid().to_string(),
                    status: PurchaseOrderStatus::Approved.into(),
                    currency: "IDR".to_string(),
                    ..Default::default()
                })
            })
            .collect();
        Ok(Response::new(BatchGetPurchaseOrdersResponse {
            purchase_orders: orders,
        }))
    }
}
