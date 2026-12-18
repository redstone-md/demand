import { deleteUser, setUserRole, type PageProps } from "@volt/api";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";
import { useLocale } from "volt-rs/navigation";

import { PageHeader } from "@/components/app/page-header";
import { Pager } from "@/components/app/pager";
import { UserAvatar } from "@/components/app/user-avatar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export const metadata = { title: "Users" };

export default function UsersPage({ data }: PageProps<"/admin/users">) {
  const t = useTranslations("admin.list");
  const locale = useLocale();
  const formatDate = (seconds: number) =>
    new Date(seconds * 1000).toLocaleDateString(locale, { dateStyle: "medium", timeZone: "UTC" });
  const pageHref = (page: number) => `/admin/users?${new URLSearchParams({ q: data.query, page: String(page) })}`;
  return (
    <>
      <PageHeader title={t("title")} description={t("count", { count: data.total })} />
      <form method="get" className="mb-4 flex max-w-sm gap-2">
        <Input name="q" defaultValue={data.query} placeholder={t("search")} aria-label={t("search")} />
        <Button type="submit" variant="outline">
          {t("searchButton")}
        </Button>
      </form>
      <div className="rounded-md border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>{t("user")}</TableHead>
              <TableHead>{t("role")}</TableHead>
              <TableHead>{t("joined")}</TableHead>
              <TableHead className="text-right">{t("actions")}</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {data.users.map((user) => (
              <TableRow key={user.id}>
                <TableCell>
                  <div className="flex items-center gap-3">
                    <UserAvatar user={user} size="sm" />
                    <div>
                      <p className="font-medium">{user.name}</p>
                      <p className="text-xs text-muted-foreground">
                        {user.email}
                        {!user.emailVerified && ` · ${t("unconfirmed")}`}
                      </p>
                    </div>
                  </div>
                </TableCell>
                <TableCell>
                  <Badge variant={user.role === "admin" ? "default" : "secondary"}>{t(`roles.${user.role}`)}</Badge>
                </TableCell>
                <TableCell className="text-muted-foreground">{formatDate(user.createdAt)}</TableCell>
                <TableCell>
                  {user.id !== data.viewer.id && (
                    <div className="flex justify-end gap-1">
                      <Form action={setUserRole}>
                        <input type="hidden" name="id" value={user.id} />
                        <input type="hidden" name="role" value={user.role === "admin" ? "member" : "admin"} />
                        <Button type="submit" variant="ghost" size="sm">
                          {user.role === "admin" ? t("makeMember") : t("makeAdmin")}
                        </Button>
                      </Form>
                      <Form action={deleteUser}>
                        <input type="hidden" name="id" value={user.id} />
                        <Button type="submit" variant="ghost" size="sm" className="text-danger">
                          {t("delete")}
                        </Button>
                      </Form>
                    </div>
                  )}
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </div>
      <Pager page={data.page} pages={data.pages} href={pageHref} className="mt-4" />
    </>
  );
}
