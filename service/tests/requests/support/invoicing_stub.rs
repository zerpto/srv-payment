use tonic::{Request, Response, Status};
use zerpto_core::helpers::format_amount;
use zerpto_proto::invoicing::v1::{
    customer_invoices_server::CustomerInvoices, vendor_bills_server::VendorBills,
    BatchGetCustomerInvoicesRequest, BatchGetCustomerInvoicesResponse, BatchGetVendorBillsRequest,
    BatchGetVendorBillsResponse, CustomerInvoice, CustomerInvoiceStatus, GetCustomerBalanceRequest,
    GetCustomerBalanceResponse, VendorBill, VendorBillStatus,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl CustomerInvoices for Stub {
    async fn batch_get_customer_invoices(
        &self,
        request: Request<BatchGetCustomerInvoicesRequest>,
    ) -> Result<Response<BatchGetCustomerInvoicesResponse>, Status> {
        self.peer()?;
        let known = [
            (
                Fixture::Invoice,
                Fixture::Customer,
                CustomerInvoiceStatus::Posted,
            ),
            (
                Fixture::DraftInvoice,
                Fixture::Customer,
                CustomerInvoiceStatus::Draft,
            ),
            (
                Fixture::OtherCustomersInvoice,
                Fixture::ArchivedCustomer,
                CustomerInvoiceStatus::Posted,
            ),
        ];
        let invoices = request
            .into_inner()
            .invoice_ids
            .into_iter()
            .filter_map(|id| {
                let (invoice, customer, status) = known
                    .iter()
                    .find(|(invoice, _, _)| invoice.uuid().to_string() == id)?;
                Some(CustomerInvoice {
                    invoice_id: invoice.uuid().to_string(),
                    customer_id: customer.uuid().to_string(),
                    status: (*status).into(),
                    currency: "IDR".to_string(),
                    total: "1000000.00".to_string(),
                    amount_due: "1000000.00".to_string(),
                    number: "INV-1".to_string(),
                })
            })
            .collect();
        Ok(Response::new(BatchGetCustomerInvoicesResponse { invoices }))
    }

    async fn get_customer_balance(
        &self,
        _request: Request<GetCustomerBalanceRequest>,
    ) -> Result<Response<GetCustomerBalanceResponse>, Status> {
        Err(Status::unimplemented("not used by payment"))
    }
}

#[tonic::async_trait]
impl VendorBills for Stub {
    async fn batch_get_vendor_bills(
        &self,
        request: Request<BatchGetVendorBillsRequest>,
    ) -> Result<Response<BatchGetVendorBillsResponse>, Status> {
        self.peer()?;
        let bill_due = format_amount(&self.0.lock().unwrap().bill_due);
        let known = [
            (
                Fixture::Bill,
                Fixture::Vendor,
                VendorBillStatus::Posted,
                bill_due.as_str(),
            ),
            (
                Fixture::SecondBill,
                Fixture::Vendor,
                VendorBillStatus::Posted,
                "500000.00",
            ),
            (
                Fixture::DraftBill,
                Fixture::Vendor,
                VendorBillStatus::Draft,
                "700000.00",
            ),
            (
                Fixture::OtherVendorsBill,
                Fixture::OtherVendor,
                VendorBillStatus::Posted,
                "1000000.00",
            ),
        ];
        let bills = request
            .into_inner()
            .bill_ids
            .into_iter()
            .filter_map(|id| {
                let (bill, vendor, status, due) = known
                    .iter()
                    .find(|(bill, ..)| bill.uuid().to_string() == id)?;
                Some(VendorBill {
                    bill_id: bill.uuid().to_string(),
                    vendor_id: vendor.uuid().to_string(),
                    status: (*status).into(),
                    currency: "IDR".to_string(),
                    total: (*due).to_string(),
                    amount_due: (*due).to_string(),
                    number: "BILL-1".to_string(),
                })
            })
            .collect();
        Ok(Response::new(BatchGetVendorBillsResponse { bills }))
    }
}
