const SHARE_FIELDS = `
    id
    host
    port
    share
    username
    domain
    requireEncryption
    root`;

export const networkSharesQuery = `query NetworkShares {
  networkShares {${SHARE_FIELDS}
  }
}`;

export const addNetworkShareMutation = `mutation AddNetworkShare($input: NetworkShareInput!) {
  addNetworkShare(input: $input) {${SHARE_FIELDS}
  }
}`;

export const updateNetworkShareAccountMutation = `mutation UpdateNetworkShareAccount($id: ID!, $input: NetworkShareAccountInput!) {
  updateNetworkShareAccount(id: $id, input: $input) {${SHARE_FIELDS}
  }
}`;

export const removeNetworkShareMutation = `mutation RemoveNetworkShare($id: ID!) {
  removeNetworkShare(id: $id) {
    id
  }
}`;

export const checkStoredNetworkShareMutation = `mutation CheckStoredNetworkShare($id: ID!) {
  checkStoredNetworkShare(id: $id) {
    totalBytes
    availableBytes
    protection
  }
}`;

export const listNetworkServerSharesMutation = `mutation ListNetworkServerShares($input: NetworkShareInput!) {
  listNetworkServerShares(input: $input)
}`;

export const localNetworkServersQuery = `query LocalNetworkServers {
  localNetworkServers {
    name
    address
    port
    workgroup
    domain
  }
}`;
