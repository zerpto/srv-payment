use tonic::{Request, Response, Status};
use zerpto_proto::partner::v1::{
    customers_server::Customers, vendors_server::Vendors, BatchGetCustomersRequest,
    BatchGetCustomersResponse, BatchGetVendorsRequest, BatchGetVendorsResponse, CustomerStatus,
    GetCustomerRequest, GetCustomerResponse, GetVendorRequest, GetVendorResponse, VendorStatus,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Customers for Stub {
    async fn get_customer(
        &self,
        request: Request<GetCustomerRequest>,
    ) -> Result<Response<GetCustomerResponse>, Status> {
        self.peer()?;
        let id = request.into_inner().customer_id;
        let status = if id == Fixture::Customer.uuid().to_string() {
            CustomerStatus::Active
        } else if id == Fixture::ArchivedCustomer.uuid().to_string() {
            CustomerStatus::Archived
        } else {
            CustomerStatus::NotFound
        };
        Ok(Response::new(GetCustomerResponse {
            status: status.into(),
            customer: None,
        }))
    }

    async fn batch_get_customers(
        &self,
        _request: Request<BatchGetCustomersRequest>,
    ) -> Result<Response<BatchGetCustomersResponse>, Status> {
        Err(Status::unimplemented("not used by payment"))
    }
}

#[tonic::async_trait]
impl Vendors for Stub {
    async fn get_vendor(
        &self,
        request: Request<GetVendorRequest>,
    ) -> Result<Response<GetVendorResponse>, Status> {
        self.peer()?;
        let id = request.into_inner().vendor_id;
        let status = if id == Fixture::Vendor.uuid().to_string()
            || id == Fixture::OtherVendor.uuid().to_string()
        {
            VendorStatus::Active
        } else {
            VendorStatus::NotFound
        };
        Ok(Response::new(GetVendorResponse {
            status: status.into(),
            vendor: None,
        }))
    }

    async fn batch_get_vendors(
        &self,
        _request: Request<BatchGetVendorsRequest>,
    ) -> Result<Response<BatchGetVendorsResponse>, Status> {
        Err(Status::unimplemented("not used by payment"))
    }
}
